# Slobodni programi za foto i video koje isporučujemo: dokle da ih doteramo

[English](FLOSS-APPS-PROPOSAL.md) · **Srpski** · Predlog, 23. decembar 2026.

Vlasnik je pitao (23. decembra 2026): Gramofon, Pero (Quill) i DreamCatcher su praktično jedini Neo programi koji koriste sve što OS može. Kako slobodni (FLOSS) programi za foto i video koje preuzimamo da postanu upotrebljiviji, lakši od originala i da koriste pune mogućnosti OS-a? Koliko je to dodatnog posla, može li deo da ode upstream kao doprinos a da nama da početnu prednost, i koliko lako dugoročno možemo da vučemo njihove apdejte? Da li od 1.3 da razvijamo svoje zamene ili da zadržimo princip *sve najbolje od otvorenog softvera, sa novim idejama*? I da li je Neo GUI za LibreOffice već upisan?

**Usvojeno 23. decembra 2026.** Vlasnik: *„Zadržati princip. Izmeniti da je Pero native aplikacija ali kodirati da već u 1.0 ima docx i odt podršku. Upisati NeoGUI za Libre Office. I Neo lice. Prihvatam sve navedeno, ubaci u korake.”* Samo dokumentacija, ništa nije kodirano. Svaka količina rada je **procena** (1 č-m = 160 sati). Radne oznake sada imaju korake u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md):

| Oznaka | Korak | Verzija |
| --- | --- | --- |
| FA-1 do FA-10 | 1080 do 1089 | 1.1 |
| FA-11 Neo lice za LibreOffice | 1090 | 1.1 |
| FA-12 provera „zadrži ili zameni” | 1091 | 1.3 |
| Neo GUI za LibreOffice (nativni office preko LibreOfficeKit-a: Abakus, Platno, Pozornica, Arhiva) | 1026 (otvoreni PR #284) | 1.1 |
| Pero DOCX, ODT, RTF (polovina 766 za Pero) | 766, prešao u 1.0 | 1.0 |

Odluke O1 do O5 dole: sve **da**, kako je predloženo; O3 promenjena: Neo GUI za LibreOffice se takođe upisuje, ne ostavlja za kasnije.

"MindCatcher" iz pitanja čitamo kao **DreamCatcher** (sa Mozgom); program MindCatcher ne postoji u dokumentaciji.

## Kratak odgovor

| Pitanje | Odgovor |
| --- | --- |
| Da li je Neo GUI za LibreOffice upisan? | **Delimično, i bez svog koraka.** Vidi odeljak 1 |
| Mogu li FLOSS programi da koriste pun OS? | Da, uglavnom **bez diranja njihovog koda**: jedan zajednički Neo most plus mali adapter po programu (FA-1 do FA-8) |
| Dodatni posao | oko **19 č-m** za foto i video programe, plus **3 č-m** za jeftino Neo lice LibreOffice-a (FA-11); povrh onoga što je već planirano (723 do 728, 787, 788, 841 do 851) |
| Deo za upstream | oko **trećine** tog posla može da se vrati: popravke automatizacije (D-Bus), srpski prevodi, jezik teksta `sr`, popravke portala i menija, Lua skripte za darktable, mpv skripte |
| Cena vučenja apdejta | samo sa dodacima oko **2,5 do 3,5 č-m godišnje** za svih šest programa; automatski "upstream voz" (FA-10) to smanjuje za oko 40 %. Fork košta 3 do 5 puta više |
| Svoje zamene od 1.3? | **Ne, zadržati princip.** Svoje zamene koštaju oko **100 do 200 č-m** i **15 do 30 č-m godišnje**, a i dalje bi mogle manje. Pravimo samo svoje *lice* gde je malo (Album, brze izmene), otvoreni *motor* ostaje |
| Ušteđeni sati | oko **12 500 do 28 500 sati** odmah (78 do 178 č-m) i oko **2 000 do 4 300 sati godišnje** posle toga |
| Moto | ***Sve najbolje od otvorenog softvera, sa novim idejama.*** / ***The best of open source, with new ideas.*** Pored *Retro, ali spreman za budućnost*, ne umesto njega |

## 1. Da li je Neo GUI za LibreOffice upisan?

Provereno u `main` (84ba1ed, 23. decembar 2026): `ROADMAP-1.0`, `ROADMAP-1.3`, lista za 1.1 (`neo-1.1/NEO-1.1-kandidati.sr.md`), `APP-NAMES`, `IN-THE-BOX`, `UPSTREAM`, `MORPHOS`.

| Šta | Gde | Verzija | Korak | Stanje |
| --- | --- | --- | --- | --- |
| **Nativni Neo office preko LibreOfficeKit-a**: Pero, Abakus, Platno, Pozornica, Arhiva kao Neo Kit programi na LibreOffice jezgru (opcija B) | lista za 1.1, stavka 1; tabela veličina u ROADMAP-1.0, red 1.1 "dogovoreno bez koraka" | 1.1 | **1026** | oko **92 č-m** |
| LibreOffice kao opcioni paket u Linux kutiji, Neo okvir, "zasnovano na LibreOffice-u" (opcija A) | lista za 1.1, stavka 1 | 1.0 kad Linux kutija radi | **1337** | otpada (vlasnik, 24. decembar 2026: Pero ima ODT i DOCX; LibreOffice dolazi sa NeoGUI-jem, 1026 i 1090) |
| *Pretvori u…* preko LibreOffice-a bez prozora, unoservera i Pandoca (opcija C) | lista za 1.1, stavka 1 | 1.0 (Pero motor i Pandoc), 1.1 (LibreOffice formati) | **1338** | usvojeno 24. decembra 2026 |
| Naš Pero čita i piše DOCX, ODT, RTF; DreamCatcher *Tabela* čita i piše ODS i XLSX, LibreOffice za teške slučajeve (opcija E) | ROADMAP-1.0, MORPHOS M15 | 1.1 | **766** (i 767 za kontakte) | planirano, oko 8 č-m |
| Svaki Linux program, i LibreOffice, u punom Neo izgledu (Qt i GTK Neo stil, meniji gore, portali) | ROADMAP-1.0 | 1.2 | **750** | planirano, 9,5 č-m |
| Office u 1.3 | ROADMAP-1.3 | — | — | ništa |

**Jedna protivrečnost za ispravku:** `APP-NAMES` i dalje kaže da je Pero zasnovan na *jezgru LibreOffice Writer-a*, a odluka od 4. decembra 2026. (opcija E, korak 766) je da je Pero naš program, a LibreOffice samo iza njega za teške slučajeve. Predlog: ispraviti red za Pero u `APP-NAMES` i red u `UPSTREAM` kad se ova strana usvoji.

**Predlog FA-11, jeftino Neo lice za LibreOffice (1.1, oko 3 č-m):** umesto čekanja nativnog office-a od 92 č-m, LibreOffice-ov sopstveni Qt 6 prikaz (već ga ima) ranije dobija Neo Qt stil iz koraka 750 deo (a), Neo traku menija (D-Bus globalni meni, 725), Neo dijalog za fajlove (portal, 726), Lux port preko UNO-a (da ga DreamCatcher, Neo BASIC i asistent mogu voditi), srpske šablone i *Pretvori u…*. Tako korisnik u 1.1 dobija LibreOffice koji izgleda i ponaša se kao Neo za oko 3 % cene; nativni office od 92 č-m ostaje posebna odluka za 1.2 ili 1.3. Srpski aspekt: šabloni za srpsku papirologiju (zahtev, izjava, CV, faktura) na oba pisma, jedan klik latinica ↔ ćirilica za ceo dokument, i LibreOffice-ov postojeći `sr-Latn` i `sr` pravopis i rastavljanje reči uključeni sami. Inspirisano: Collabora Office (LibreOfficeKit, 2015), KDE Plasma integracija LibreOffice-a (kf5/qt6 VCL dodatak, 2010-te).

## 2. Šta znači "pun OS": uzor su Gramofon, Pero i DreamCatcher

Ova tri programa su pisana za Neo, pa dosežu svaku sistemsku uslugu. Tabela je lista prema kojoj se meri isporučeni FLOSS program, sa načinom da dobije svaki deo **bez forka**.

| Neo funkcija | Gramofon, Pero, DreamCatcher je imaju | Kako je FLOSS program dobija | Vrsta |
| --- | --- | --- | --- |
| **Lux port** (port za skripte u ARexx stilu) | da | most do sopstvene automatizacije programa: GIMP 3 Python dodatak, Inkscape akcije preko D-Bus-a, Kdenlive D-Bus, darktable Lua, mpv JSON IPC, gThumb ekstenzija | dodatak (FA-1) |
| **Datatypes i Smart Drop** | da | MIME tipovi i sličice već postoje; Neo dodaje mete koje kažu *"NeoFilm: dodaj 3 klipa u korpu"* | Neo usluga |
| **Neo Razvodnik** (šalje fajl ili adresu pravom programu) | da | pravila zovu Lux most | Neo usluga |
| **Neo traka menija i stavke pull-down menija** | da | D-Bus globalni meni (korak 725) | već planirano |
| **Neo dijalog za fajlove, Neo izgled, stanar** | da | portali (726), GTK i Qt Neo stil (723, 750) | već planirano |
| **Opcije Mozga po programu** (korak 897) | da | most javlja izabrane presete i skorašnje radnje (samo lokalno); Mozak predlaže, nikad ne menja kod | dodatak (FA-7) |
| **DreamCatcher veze i objekat Zadatak** | da | *Pošalji u DreamCatcher* i *Otvori iz mape* kroz most | dodatak (FA-5) |
| **Vremeplov snimci, Grim Reaper** | da | snimak fascikle projekta pre izvoza ili snimanja preko; Grim Reaper zaustavlja samo program koji pada i nudi poslednji autosnimak | Neo usluga (FA-8) |
| **Neo DOS i Neo BASIC komande** | da | komande `SLIKA`, `FILM`, `ALBUM` koje zovu program bez prozora (GIMP batch, `inkscape --actions`, `melt`, `darktable-cli`, `mpv`) | dodatak (FA-6) |
| **Režim vidžeta i Pločice** | da | male Neo Kit pločice koje pričaju sa programom: red za render, slajd-šou, sada svira | dodatak (FA-3, FA-5) |
| **F1 pomoć, prečice sa Win tasterom, SR i EN** | da | 727, 733, 735; srpski prevodi upstream | planirano + upstream |
| **Logička imena** (`WORK:`, `FONTS:`, `SAMPLES:`) | da | most ih preslikava u putanje u podešavanjima programa (fontovi, palete, LUT fascikle) | dodatak (FA-1) |

Pošten zaključak: razlika nije u izgledu (to pokrivaju 723 do 728 i 750) nego u **vezama**: skripte, Mozak, DreamCatcher, Vremeplov, Neo DOS i vidžeti. Jedan zajednički most zatvara većinu toga.

## 3. Program po program

Već planirano i ovde se ne broji ponovo: izgled i podešavanje 723 do 727, nativne ljuske 728, najnoviji paketi 732, dodaci 787, zakrpe 788, koraci za slabosti 841 do 851, *Uđi u fajl* 793.

### 3.1 Šta svaki program dobija

| Neo program | Zasnovan na | Šta dobija od punog OS-a | Lakše od originala | Srpski ili jugo aspekt | Inspirisano |
| --- | --- | --- | --- | --- | --- |
| **Album** (gledanje i sređivanje fotografija) | gThumb | Lux port, Smart Drop, pločica za slajd-šou, *Pošalji u DreamCatcher* (putovanje postaje tabla), mesta na Mapi, Mozak uči tvoja pravila sređivanja | otvara se na *Danas, Ovaj mesec, Mesta, Ljudi koje si imenovao*; bez podešavanja kataloga; jedno dugme *Napravi album za štampu* | mesta u Srbiji na ćirilici ili latinici po jeziku teksta; šabloni albuma *Slava* i *Svadba* | iPhoto (Apple, 2002), Picasa (Google, 2004, samo ideje) |
| **Bioskop** (gledanje videa) | mpv | Lux port preko JSON IPC (vrlo lako), pločica *sada svira*, Neo DOS `PUSTI`, nastavak gledanja po profilu | jedan prozor, titlovi i zvuk bez strane podešavanja | **Titlovi na latinici ili ćirilici** po želji: srpski titlovi su često latinicom, Bioskop presloviljava u hodu; šablon liste *Veče jugoslovenskog filma* | QuickTime Player (Apple, 1991), MPC-HC (2006) |
| **NeoPhoto, rasterski deo** | GIMP 3 | Lux port kroz Python dodatak, preseti Mozga, istorija u Vremeplovu, Neo BASIC `SLIKA` za grupnu obradu, DreamCatcher tabla raspoloženja tamo i nazad | **Lak režim (Lako)**: početni ekran po zadatku (*Iseci i ispravi*, *Sredi portret*, *Ukloni predmet*, *Tekst na fotografiji*), dvanaest alata, pun GIMP jedan prekidač dalje | ćirilični tekst sa srpskim kurzivnim oblicima (844) podrazumevano; palete iz izgleda Srbija i Jugonostalgija | Photoshop Elements vođene izmene (Adobe, 2000-te), Paint.NET (2004) |
| **NeoPhoto, vektorski deo** | Inkscape 1.x | Lux port preko Inkscape akcija i D-Bus-a, simboli i palete iz `WORK:Libraries/` (849), Neo DOS `CRTEŽ IZVEZI` za ikone | Lak režim: *Plakat*, *Pozivnica*, *Logo*, *Nalepnica*, *Školski natpis*, gotovi A4 i A3 okviri | školski i kancelarijski natpisi na oba pisma; pozivnice za slavu i svadbu; tabak Dijaninih nalepnica | CorelDRAW šabloni (1990-te), Canva (2013, samo ideje) |
| **NeoFilm** | Kdenlive i MLT | Lux port preko D-Bus-a, pločica reda za render na Traci, **DreamCatcher storiboard → vremenska linija**, muzička podloga iz Gramofona sa stišavanjem ispod govora, snimak u Vremeplovu pre izvoza, `FILM RENDER` u Neo DOS-u | **Brza montaža**: ubaci klipove, skrati, naslov, muzika, izvoz u jednom redu; puna vremenska linija jedan prekidač dalje | šabloni naslova *Vesti*, *Slava*, *Svadba*, *Priredba* na oba pisma; glasnoća po EBU R128 kako je koristi RTS; LUT *Beograd '85* (847) | iMovie (Apple, 1999), Windows Movie Maker (2000) |
| **NeoPhoto Razvij RAW** | darktable (842) | Lux port kroz Lua, sličice u Albumu, Mozak uči tvoju početnu obradu | preset *Automatski početak* i četiri klizača na vrhu, pun spisak modula skriven dok ne zatražiš | **Izgledi jugoslovenskih filmova**: crno-beli preseti *Efke* (Fotokemika, Samobor), napravljeni iz otvorenih merenja, imena za proveru | Lightroom preseti (Adobe, 2007), darktable stilovi (2009) |
| **NeoFilm animacija** | Glaxnimate (848) | animirani naslovi čuvani u `WORK:Libraries/`, koriste ih NeoFilm i Pero | pet gotovih animiranih naslova, menjaš samo tekst | set animiranih naslova u duhu **Zagrebačke škole crtanog filma** (Zagreb film, od 1950-ih), naši sopstveni crteži | After Effects šabloni (Adobe, 1993) |

### 3.2 Dodatni posao, deo za upstream i dugoročna cena

| Oznaka | Šta | Verzija | Dodatni posao | Deo koji ide upstream | Inspirisano |
| --- | --- | --- | --- | --- | --- |
| **FA-1** | **`neo-bridge.library`**: jedan most od Lux porta, Datatypes, Razvodnika, logičkih imena, Mozga i Vremeplova do D-Bus-a, Python-a, Lua i JSON IPC; jedan fajl adaptera po programu | 1.1 | 4 č-m | popravke D-Bus-a i automatizacije nađene usput (Kdenlive, Inkscape) | ARexx (Amiga, 1987; u AmigaOS 2.0, 1990), D-Bus (freedesktop.org, 2006), KParts (KDE, 2000) |
| **FA-2** | **Lak režim (Lako)** u NeoPhoto-u (GIMP i Inkscape), NeoFilm-u i Razvij RAW: početni ekran po zadatku, kratak set alata, jedan prekidač do punog programa; kao dodaci i sačuvani radni prostori | 1.1 | 3 č-m | ne mora; ideja "jednostavne kutije alata" može se ponuditi GIMP UX timu | Photoshop Elements (2001), iMovie (1999) |
| **FA-3** | **Album i Bioskop potpuno povezani**: Lux portovi, pločice slajd-šou i sada svira, titlovi latinica ↔ ćirilica uživo, `PUSTI` i `ALBUM` u Neo DOS-u | 1.1 (deo za Bioskop može na kraj 1.0) | 2 č-m | mpv korisničke skripte na mpv listu skripti; popravke gThumb ekstenzija | MPC-HC (2006), Amiga datatypes (1992) |
| **FA-4** | **Jedan NeoPhoto prozor nad dva programa** (verzija sa dodacima, pre 728): *Uredi kao vektor* i *Uredi kao fotografiju* predaju jedan fajl između GIMP-a i Inkscape-a sa sačuvanim slojevima | 1.1 | 1,5 č-m | ništa | Affinity persone (Serif, 2015) |
| **FA-5** | **NeoFilm sa DreamCatcher-om i Gramofonom**: tabla storiboarda → Kdenlive projekat, muzička podloga sa stišavanjem iz Gramofona, pločica reda za render | 1.1 | 2,5 č-m | popravke MLT-a ili Kdenlive-a ako uvoz projekta zatreba | Storyboard Pro (Toon Boom, 2000-te), automatsko stišavanje u Final Cut Pro X (Apple, 2011) |
| **FA-6** | **Neo DOS i Neo BASIC za medije**: `SLIKA SMANJI`, `SLIKA SREDI`, `CRTEŽ IZVEZI`, `FILM RENDER`, `RAW RAZVIJ`, dvojezično (EN `PHOTO`, `DRAW`, `FILM`, `RAW`) | 1.1 | 1,5 č-m | ništa | ImageMagick (1990), AmigaDOS skripte (1985) |
| **FA-7** | **Kuke Mozga** u ovim programima (koristi 897): uči presete, ciljeve izvoza, tekstove naslova; samo lokalno, dečji profil odvojeno | 1.1 | 1 č-m | ništa | sam korak 897 |
| **FA-8** | **Vremeplov i Grim Reaper za projekte**: snimak pre izvoza ili snimanja preko, pad → ponuđen poslednji autosnimak | 1.1 | 1 č-m | popravke autosnimanja ako se nađu | Premiere auto-save, Guru Meditation (Amiga, 1985) |
| **FA-9** | **Upstream paket ovog posla** (unutar 788): popravke automatizacije, srpski prevodi GIMP-a, Inkscape-a, Kdenlive-a, gThumb-a i darktable-a održavani na 100 %, jezik teksta `sr`, popravke portala i globalnog menija, darktable Lua skripte u `darktable-org/lua-scripts` | 1.1, stalno | 1 č-m | **sve** | 788 |
| **FA-10** | **Upstream voz**: CI pravi najnoviji upstream Flatpak svakog programa sa Neo dodacima, pušta test listu iz 727 sa snimcima ekrana u svakom izgledu i javlja šta se pokvarilo pre nego što korisnik vidi | 1.1 | 1,5 č-m | izveštaji upstream-u kad je greška njihova | Debian autopkgtest (2000-te), openQA (openSUSE, 2010-te) |
| **FA-11** | **Jeftino Neo lice za LibreOffice** (odeljak 1) | 1.1 | 3 č-m | popravke Qt 6 prikaza i srpski šabloni za LibreOffice | Collabora Office (2015) |
| **FA-12** | **Kontrolna tačka u 1.3 "zadrži ili zameni"**: jedan pregled po programu po pravilima iz odeljka 4 | 1.3 | 0,25 č-m | — | — |
| | **Ukupno** | | **oko 22 č-m** (foto i video: 19, LibreOffice: 3); oko 7 č-m toga je posao koji izlazi iz Nea kad ga upstream prihvati | | |

### 3.3 Koliko je lako vući apdejte

Ritam izdanja je iz istorije izdanja samih programa (provereno u [APP-GAPS.sr.md](APP-GAPS.sr.md), 16. decembar 2026; ritam je približan). Sati po izdanju su za proveru Neo dodataka, izgleda i test liste (20 do 40 sati iz 727 i 732).

| Program | Izdanja godišnje (oko) | Samo dodaci, po izdanju | Sa našim zakrpama koje čekaju upstream | Sa forkom |
| --- | --- | --- | --- | --- |
| GIMP | 2 do 3 | 25 h | 40 h | 80 do 120 h |
| Inkscape | 2 do 3 | 20 h | 35 h | 80 h |
| Kdenlive i MLT | 3 (april, avgust, decembar) | 30 h | 45 h | 100 do 150 h |
| gThumb | 2 | 15 h | 20 h | 50 h |
| darktable | 2 | 15 h | 25 h | 80 h |
| mpv | 2 | 5 h | 10 h | 30 h |
| **Godišnje, svih šest** | **oko 14 izdanja** | **oko 400 do 550 h = 2,5 do 3,5 č-m** | oko 4 do 5 č-m | oko 9 do 14 č-m |
| sa upstream vozom (FA-10) | | **oko 1,5 do 2 č-m** | | |

Pravilo koje ovo drži jeftinim je već usvojeno u [UPSTREAM.sr.md](UPSTREAM.sr.md): prvo dodatak, pa zakrpa upstream, fork tek posle jasnog "ne", a prihvaćena zakrpa izlazi iz Nea. Nativne ljuske iz koraka 728 (Neo Kit nad GEGL-om i MLT-om) su u sredini: API motora se menja ređe od interfejsa programa, oko 3 do 4 č-m godišnje za obe.

## 4. Svoje zamene od 1.3, ili zadržati princip?

| | **A. Svoje zamene od 1.3** | **B. Zadržati "sve najbolje od otvorenog softvera, sa novim idejama"** (preporuka) |
| --- | --- | --- |
| Šta | Neo-ov foto editor, vektorski editor, video editor i preglednik, pisani u Rust-u na Neo Kit-u | Isporučiti najbolje FLOSS programe, dati im Neo lice, Neo veze (FA-1 do FA-8) i naše nove ideje; popravke vratiti |
| Posao odmah | foto editor na kućnom nivou 30 do 60 č-m, vektor 25 do 50, video 40 do 80 (na FFmpeg-u i GStreamer-u), preglednik 5 do 8: **oko 100 do 200 č-m**, više od svih numerisanih koraka 1.1 | **oko 22 č-m** (ova strana) |
| Posao svake godine | 15 do 30 č-m (greške, novi foto-aparati, kodeci, formati, kompatibilnost fajlova) | 2,5 do 3,5 č-m, 1,5 do 2 sa vozom |
| Šta korisnik dobija | godinama kasnije, manje funkcija nego što GIMP, Inkscape i Kdenlive imaju danas | od 1.1 pun skup funkcija plus Neo lakši režimi |
| Poznati programi | ne; tutorijali i navike iz sveta ne važe | da: svaki tutorijal za GIMP, Inkscape i Kdenlive i dalje važi, a Lak režim je na vrhu |
| Kompatibilnost fajlova | mora da se gradi iznova (XCF, SVG, Kdenlive projekti, PSD uvoz) | dolazi sa programom |
| Rizik | veliki projekat koji odlaže sam OS | upstream može da promeni pravac; odgovor je pravilo o forku i kontrolna tačka u 1.3 |

**Preporuka: B.** Štedi oko **78 do 178 č-m (12 500 do 28 500 sati)** odmah i oko **12 do 27 č-m (2 000 do 4 300 sati) svake godine**, daje pune funkcije od prvog dana i zadržava programe koje ljudi već znaju. Sami pravimo **lice i veze**, tamo gde je Neo zaista drugačiji: Lak režim, Lux port, Mozak, DreamCatcher, Vremeplov, Neo DOS, srpski rad.

**Gde naš kod i dalje ima smisla** (već u planu ili malo):

| Naš deo | Zašto | Gde |
| --- | --- | --- |
| Album nativno u Neo Kit-u na idejama gThumb-a | preglednik je mali, koristi se svaki dan i lice je sistema | 728, 5 do 8 č-m |
| *Uđi u fajl*: iseci, okreni, skrati u Ormaru | male izmene ne treba da otvaraju veliki program | 793, 2,5 č-m |
| Neo Kit ljuske nad GEGL-om i MLT-om | naše lice, otvoreni motor | 728 |
| Gramofon, Pero, DreamCatcher | već su naši; ostaju uzor | — |

**Kontrolna tačka u 1.3 (FA-12)** menja program našim samo ako važi nešto od ovoga: upstream odbije promenu koja nam treba i fork naraste preko oko 1 č-m godišnje; projekat ne izda ništa 18 meseci; licenca se promeni u onu koju Neo ne može da isporuči; ili bi mali naš program jasno bolje služio korisniku (kao kod Albuma). Inače program ostaje.

## 5. Moto

| Predlog | SR | EN |
| --- | --- | --- |
| **Glavni (preporuka)** | ***Sve najbolje od otvorenog softvera, sa novim idejama.*** | ***The best of open source, with new ideas.*** |
| Kratak, za prozor O programu | *Otvoren motor, Neo srce.* | *Open engine, Neo heart.* |

Stoji pored usvojenog mota *Retro, ali spreman za budućnost* i lajtmotiva *Lako za oko, lako za ruku, lako za rad, i prava zabava*, i slaže se sa postojećom upstream rečenicom *Gradimo na slobodnom softveru i vraćamo*. Predložena mesta: README ispod mota, FEATURES odeljak 6, UPSTREAM, prozor O programu u NeoPhoto-u, NeoFilm-u i Albumu, i plan promocije (liste `PLANIRANI-UPDATEI` i `PLANNED-UPDATES`, kad se usvoji). Srpski aspekt: *sa novim idejama* podseća na jugoslovensku scenu kućnih računara osamdesetih (Galaksija, 1983, napravljena od delova koje je svako mogao da nabavi, sa novim idejama na vrhu).

## 6. Odluke za vlasnika

| # | Pitanje | Predlog |
| --- | --- | --- |
| O1 | Zadržati princip (B) i odustati od svojih zamena kao teme 1.3? | Da, uz kontrolnu tačku FA-12 |
| O2 | FA-1 do FA-10 u 1.1 (oko 19 č-m)? 1.1 ima mesta; 1.2 je skoro pun | Da; deo FA-3 za Bioskop na kraj 1.0 ako ima mesta |
| O3 | FA-11 jeftino Neo lice za LibreOffice u 1.1, a nativni office od 92 č-m na kasniju odluku? | Da |
| O4 | Usvojiti moto *Sve najbolje od otvorenog softvera, sa novim idejama* (i kratki *Otvoren motor, Neo srce*)? | Da, oba |
| O5 | Ispraviti red za Pero u APP-NAMES i UPSTREAM (Pero je naš, ne LibreOffice jezgro)? | Da, u PR-u za usvajanje |

Kad vlasnik kaže da, stavke dobijaju brojeve koraka od sledećeg slobodnog broja u `main` (posle otvorenih PR-ova sa predlozima), a tabele veličina u ROADMAP-1.0 i liste planiranih apdejta se dopunjuju kako pravilo traži.
