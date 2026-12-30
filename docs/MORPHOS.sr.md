# MorphOS: ideje vredne preuzimanja

[English](MORPHOS.md) · **Srpski** · Plan, 28. novembar 2026; deo MorphOS 3.x i BasicWorks dodat 16. decembra 2026.

**MorphOS** (prva javna izdanja od 2000, redovna izdanja od 2002. na PowerPC Mac-ovima i Pegasos pločama) je sistem u Amiga duhu koji je sačuvao Amiga osećaj i učinio ga brzim i modernim: radna površina *Ambient*, MUI programi, brzo pokretanje i miran, dosledan izgled. NBPOS već mnogo uzima od Amige ([AMIGA.sr.md](AMIGA.sr.md)); ova strana navodi sedam svakodnevnih pogodnosti koje korisnici MorphOS-a vole. Sve ovde je **[1.0]**: samo softver, na običnim x86_64 i ARM računarima, Neo hardver nije potreban.

Zasluge navodimo što poštenije možemo. Gde detalj iz MorphOS originala još treba proveriti na pravoj MorphOS mašini, red to i kaže; ispravke su dobrodošle kao issue.

| # | Funkcija u NBPOS-u | Šta radi | Inspirisano sa (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| M1 | **ISO montiran desnim klikom** | Desni klik na `.iso` (ili `.img`, `.dmg`, `.adf`, `.hdf`) u Ormaru Pro › *Montiraj*: pojavi se kao ikona diska sa imenom na stolu i u Neo DOS-u (`CD0:`), podrazumevano samo za čitanje; *Izbaci* ga demontira. Datatypes prepoznaju sliku po sadržaju, pa radi i fajl sa pogrešnim nastavkom. Bez terminala i bez lozinke | Montiranje slika diska iz Ambient-a u MorphOS-u (2002+) | Windows 8 dvoklik na ISO (2012), macOS DiskImageMounter (2001), GNOME Disk Image Mounter |
| M2 | **Arkada: čarobnjak za Amigu** | Jedno vođeno podešavanje Amiga emulacije u Arkadi: nađi ili kupi legalne Kickstart ROM-ove (ili koristi besplatni AROS ROM), podesi Workbench 3.1 ili 3.2 sa svojih diskova, izaberi model (A500, A1200, A4000), dodaj WHDLoad igre iz foldera i sve sačuvaj kao jednu kutiju u Arkadi. Ništa zaštićeno autorskim pravom ne dolazi uz NBPOS | MorphOS paketi zajednice kao Chrysalis koji podešavaju emulaciju odjednom (detalj treba proveriti); Amiga Forever (Cloanto, Windows, 1997) | čarobnjaci za podešavanje u WinUAE i FS-UAE |
| M3 | **Meniji na dugmićima prozora** | Desni klik na dugme za zatvaranje, uvećanje ili spuštanje prozora otvara mali meni: *Spusti sve ostale*, *Pošalji pozadi*, *Preko celog ekrana*, *Premesti na › Monitor 2*, *Uvek na vrhu*, *Smotaj u naslovnu traku*. Dugi pritisak radi isto na ekranu osetljivom na dodir | Dugmići prozora u MorphOS Ambient-u (kako ih opisuju korisnici MorphOS-a; detalj treba proveriti) | Windows sistemski meni na naslovnoj traci (1985), klasični Mac WindowShade (Mac OS 8, 1997) |
| M4 | **Disk kao fajl** | Ormar Pro prikazuje svaki disk i particiju kao fajl u `DEVS:Diskovi/` (`NVMe0.raw`, `USB1-part2.raw`); kopiraš ga i dobiješ punu rezervnu kopiju, kopiraš sliku na njega i vratiš je. Uvek iza Brave i izričite potvrde *Upiši na disk* koja kaže ime, veličinu i model diska; sistemski disk je ovde samo za čitanje | Direktan pristup uređaju u MorphOS-u (detalj treba proveriti); Unix fajlovi uređaja i `dd` (sedamdesete) | Linux `/dev/sdX`, macOS `/dev/diskN`, Raspberry Pi Imager |
| M5 | **Traka putanje (breadcrumb) u Ormaru Pro** | Iznad fajlova putanja kao dugmad (`DH1:` › `Posao` › `Škola` › `2026`); klik na jedno vraća nazad, spuštanje fajla na njega ga premešta tamo, desni klik pokazuje susedne foldere | Traka za kretanje po fiokama u MorphOS Ambient-u (MorphOS je ima; AmigaOS 4.1 bez Directory Opus-a nema) | Windows Vista Explorer (2007), GNOME Files, macOS Finder traka putanje |
| M6 | **Emulacija u prozoru** | Svaki emulator u Arkadi može da radi u običnom prozoru na stolu, uvećan sa oštrim pikselima, pored drugih programa, a ne samo preko celog ekrana; Neo + Enter menja. Uz povlačenje ekrana ([AMIGA.sr.md](AMIGA.sr.md), A10) Amiga preko celog ekrana može da se povuče nadole da se vidi sto | MorphOS E-UAE na javnom ekranu, `screen_type=public` (2000-te) | WinUAE i FS-UAE u prozoru, RetroArch u prozoru |
| M7 | **Istorija ostave (Isečci)** | Poslednjih 50 kopiranih stavki (tekst, slike, fajlovi, veze) na Traci: klik na ikonu ostave ili Neo + Shift + V, izabereš stavku i ona se nalepi; često korišćene se mogu zakačiti; lozinke iz Ključara se nikad ne čuvaju; *Očisti* je prazni. U Dečjoj sobi isključeno dok odrasla osoba ne uključi | MorphOS alati zajednice za ostavu (detalj treba proveriti); Amiga ConClip i clipboard jedinice (1990) | Windows istorija ostave (2018), KDE Klipper, Ditto |

**Ime:** u ranom konceptu istorija ostave se zvala *Zbirka*. *Kolekcija* je sada program za katalog muzike, filmova i knjiga ([EVERYDAY-APPS.sr.md](EVERYDAY-APPS.sr.md)), pa se istorija ostave od sada zove **Isečci** (EN: *Clips*), da se imena ne mešaju.

## Demo i video

`docs/html/sr/demo/neo-morphos.html` (EN: `docs/html/en/demo/neo-morphos.html`) sa obilaskom, i video od 0:36 snimljen iz njega, `docs/video/sr/NBPOS-iz-morphos-a-sr.mp4` (EN: `docs/video/en/NBPOS-from-morphos-en.mp4`), sa oznakom „plan, još nije kodirano”.

## Koraci kodiranja i procena

Posle koraka 214 ([MAP.sr.md](MAP.sr.md)):

| Korak | Posao |
| --- | --- |
| 215 | Montiranje slike desnim klikom: čitač ISO 9660 i UDF u Tvrđavi (samo za čitanje), loop montiranje u Linux kutiji, *Montiraj* i *Izbaci* u Ormaru Pro i Neo DOS-u (`MOUNT`, `EJECT`) |
| 216 | Traka putanje u Ormaru Pro, sa spuštanjem za premeštanje i menijima suseda; **prvi deo kodiran** (runda 13, 24. decembar 2026: `PUTANJA`, REAL-PC-TEST 4ch) |
| 217 | Meniji na dugmićima svakog Neo Kit prozora; isti meni na naslovnoj traci |
| 218 | Isečci: istorija ostave na Traci, kačenje, izuzimanje Ključara, pravilo Dečje sobe |
| 219 | Emulacija u prozoru: režim prozora i oštro uvećanje piksela za svaki emulator u Arkadi, Neo + Enter |
| 220 | Arkada čarobnjak za Amigu: nalaženje ROM-ova (Amiga Forever, AROS ROM), podešavanje Workbench-a sa korisnikovih diskova, uvoz WHDLoad foldera, jedna kutija u Arkadi; **prvi deo kodiran** (runda 13, 24. decembar 2026: `AMIGA ROMS`, REAL-PC-TEST 4ch) |
| 221 | Disk kao fajl: sirove slike u `DEVS:Diskovi/` iza Brave, rezervna kopija i vraćanje uz potvrdu sa imenom diska |

Oko **9 čovek-meseci**: montiranje slika 1,5, traka putanje 0,5, meniji na dugmićima 1, Isečci 1, emulacija u prozoru 1, čarobnjak za Amigu 2,5, disk kao fajl 1,5. Svaki korak sa testom pokretanja ili testom snimka ekrana.

## Drugi Amiga putevi: p.OS, Amithlon i Amiga Anywhere (dodato 29. novembra 2026)

MorphOS je bio jedan od nekoliko pokušaja oko 2000. da se Amiga ponese dalje. Tri druga nisu uspela kao proizvodi, ali su ostavila dobre ideje. NBPOS od svakog uzima po jednu konkretnu stvar. Sve tri su **[1.0]**.

### p.OS (proDAD, 1996 do 1998)

**Istorija.** p.OS je bio nov operativni sistem za Amigu nemačke firme proDAD, prikazan 1996. i 1997. Prvo je radio na 68k Amigama i pisan je da bude prenosiv (planirani su PowerPC i drugi procesori; ovo i tačne datume treba proveriti). Imao je nov API zasnovan na objektima, sopstvenu radnu površinu i sloj saglasnosti za AmigaOS programe. Razvoj je stao kada je Gateway kupio Amigu i izabrao drugi put (detalj treba proveriti). PowerPC Amige tog vremena koristile su PowerUP (phase5, 1997) i WarpOS (Haage & Partner, 1998) uz AmigaOS, ne p.OS.

**Šta je radilo dobro.** Dok je AmigaOS verovao svakom programu da vrati ono što je uzeo, p.OS je **pratio resurse**: memorija, otvoreni fajlovi, zaključavanja, prozori i portovi pripadali su zadatku i oslobađali se kad se zadatak završi ili sruši. API je bio zasnovan na objektima i verzionisan, a saglasnost sa starim programima planirana od prvog dana, a ne dodata kasnije.

**Šta NBPOS uzima.** **P1, Pospremanje posle programa:** Tvrđava već oslobađa memoriju i fajlove kad se program završi; NBPOS ide dalje i vraća i ono što živi na površini i u servisima: ikone na Traci, pločice, unose u Isečcima, Exec-N portove za poruke, `ASSIGN`-ove koje je program napravio, privremene `ENV:` vrednosti, tajmere i pravila Plumber-a. Domar prikaže red „Pospremljeno posle Pera: 3 porta, 1 ikona na Traci, 12 MB", a Neo DOS `PROCS` pokazuje šta svaki program drži. Inspirisano: praćenje resursa u p.OS-u (proDAD, Amiga, 1996; detalj treba proveriti). Viđeno i u: čišćenje procesa u Unix-u (1970-te), BeOS aplikacioni server (1995).

### Amithlon (Harald Frank i Bernd „Bernie" Meyer, 2001 do 2002)

**Istorija.** Amithlon je pokretao AmigaOS 3.9 na običnom x86 PC-u, bez drugog sistema koji se prvo učitava. Najavljen je kao „AmigaOS x86" na AmiWest-u u julu 2001. (Harald Frank iz VMC-a i Bernie Meyer, autor UAE JIT-a) i prodavan uz AmigaOS 3.9 firme Haage & Partner (detalje prodaje treba proveriti). Ispod je bilo malo, izmenjeno Linux jezgro pokrenuto sa CD-a, samo kao sloj za hardver, sa brzim 68k JIT-om koji je pokretao AmigaOS, i Linux drajverima vidljivim AmigaOS-u za diskove, mrežu i zvuk (detalje dizajna treba proveriti u Amithlon FAQ-u). Prodaja je prestala 2002. zbog sporova oko licenci (to prenose korisnici, pročitani izvori to ne potvrđuju). Kasniji projekat otvorenog jezgra nastavio ga je neko vreme (2006).

**Šta je radilo dobro.** Na jeftinom Pentiumu AmigaOS je delovao brže nego na bilo kojoj pravoj Amigi. CD za pokretanje, bez instalacije, drajveri samog PC-a, a Amiga programi radili su kao da su izvorni.

**Šta NBPOS uzima.** Prvo potvrda: NBPOS već koristi Linux samo kao domen drajvera ispod Tvrđave, ista opklada kao Amithlon. **P2, klasična sesija iz menija za pokretanje:** u meniju za pokretanje NBPOS-a (drži Esc) korisnik može da izabere sačuvanu Arkadnu kutiju, na primer *Amiga 1200 sa Workbench 3.2* ili *Atari Falcon sa FreeMiNT-om* ([ATARI.sr.md](ATARI.sr.md), T8). NBPOS se pokrene sa najmanjim skupom servisa i ide pravo u taj emulator preko celog ekrana, sa uključenim JIT-om, mrežom preko bsdsocket mosta, deljenim folderom kao `DH1:` i zvukom; deluje kao zaseban računar. Izlazak iz sesije vraća u meni za pokretanje. Korisno i za retro PC klubove i štandove na sajmovima. Inspirisano: Amithlon (Harald Frank i Bernie Meyer, x86 PC, 2001). Viđeno i u: AmiKit i Icaros Desktop (AROS na x86, 2000-te i 2010-te), Batocera (2010-te).

### Amiga Anywhere i Tao intent (Tao Group, 1998 do oko 2005)

**Istorija.** Tao Group (UK, osnovan 1992; ideje programera igara Chrisa Hinsleyja, suosnivač Francis Charig) napravio je **VP**, virtuelni procesor: programi su pisani za VP (VP2 od 1998, koji izražava C, C++ i Javu), čuvani kao VP kod i prevođeni u kod pravog procesora pri učitavanju. Elate je bio ugrađeni sistem oko njega, kasnije nazvan **intent**, oko 500 KB za grafički interfejs, multimediju, fontove i Javu. Amiga Inc. ga je licencirao kao **Amiga Digital Environment (AmigaDE)** 2000; male igre i programi prodavani su kao **Amiga Anywhere** za Windows, Linux i ručne uređaje poput Sharp Zaurusa (godine i platforme treba proveriti). Isti Doom binarni fajl radio je na više procesora bez ponovnog prevođenja.

**Šta je radilo dobro.** Jedan fajl programa za svaki procesor, sićušni programi, brzina skoro kao izvorni kod jer se prevođenje radi jednom pri učitavanju, a ne interpretira.

**Šta NBPOS uzima.** **P3, Neo Anywhere programi:** mali Neo programi (pločice, igre iz Dečje sobe, prevedeni Neo BASIC programi, čuvari ekrana, školske vežbe) mogu da se spakuju kao **WebAssembly** sa WASI-jem umesto izvornog binarnog fajla. Jedan fajl radi na x86_64 i ARM-u; pri instalaciji NBPOS ga jednom prevede u izvorni kod (unapred, sa Wasmtime-om i Cranelift-om) i čuva rezultat u kešu, pa se pokreće izvornom brzinom. Svaki radi u pesku koji vidi samo foldere i portove koje Brava dozvoli. Isti fajl može da radi u pregledaču kao demo. Veliki programi ostaju izvorni. Inspirisano: Tao Group VP i intent (1998), Amiga Anywhere (Amiga Inc., 2001; godinu treba proveriti). Viđeno i u: Java (1995), .NET (2002), WebAssembly (2017).

### Koraci

Posle Atari dela ([ATARI.sr.md](ATARI.sr.md), koraci 345 do 350):

| Korak | Posao |
| --- | --- |
| 351 | P1, Pospremanje posle programa: vlasništvo nad ikonama na Traci, pločicama, unosima u Isečcima, portovima, assign-ovima, privremenim `ENV:` vrednostima, tajmerima i pravilima Plumber-a; pospremanje na izlazu i pri padu; red u Domaru i detalji u `PROCS`; test pada |
| 352 | P2, klasična sesija iz menija za pokretanje: sačuvane Arkadne kutije u meniju za pokretanje, minimalno pokretanje, emulator preko celog ekrana sa JIT-om, bsdsocket most, deljeni folder, zvuk, povratak u meni za pokretanje |
| 353 | P3, Neo Anywhere okruženje: WebAssembly sa WASI-jem (Wasmtime), prevođenje unapred pri instalaciji sa kešom, pravila Brave po programu, test na x86_64 i na ARM-u |
| 354 | P3, Neo Anywhere pakovanje: pločice, igre iz Dečje sobe i prevedeni Neo BASIC programi kao `.wasm` paketi, jedan fajl za oba procesora, demo u pregledaču |

Oko **12 čovek-meseci**: Pospremanje 4, klasična sesija 3, Neo Anywhere okruženje 3, pakovanje 2. Sa Atari delom: koraci 345 do 354, oko 29 čovek-meseci.

## MorphOS 3.x i BasicWorks: šta još da uzmemo (dodato 16. decembra 2026)

Vlasnik je pitao (13. decembar 2026): *„Poslednje izdanje MorphOS-a donelo je dva paketa, PageBasics i CellBasics. Možemo li nešto da naučimo i da ugradimo u Quill i DreamCatcher? Proveri release notes svih izdanja MorphOS-a.“* Pročitali smo strane BasicWorks-a u MorphOS biblioteci i release notes za MorphOS 3.0, 3.10 i 3.12 do 3.22 na morphos-team.net. Uzimamo samo ideje, kod MorphOS-a se ne kopira (MorphOS je zatvorenog koda). Pravilo ostaje: **funkcije idu u postojeće programe**, svaka dobija stavku u start meniju ili ikonu i stavku u pull-down meniju.

### Šta smo pročitali

| Izvor | Šta donosi | Godina |
| --- | --- | --- |
| **BasicWorks** (PageBasics i CellBasics), novo u MorphOS-u 3.21 | Mali nativni kancelarijski paket: PageBasics piše dokumente sa slikama, oblicima, simbolima, emodžijima, obeleživačima, linkovima, komentarima, unakrsnim referencama, sadržajem, tabelama, listama i proverom pravopisa, i otvara i snima DOCX, ODT i RTF; CellBasics je tabelarni program sa formulama kompatibilnim sa Excel-om (stotine funkcija), CSV, XLSX i ODS, tipovima ćelija za datum, vreme, trajanje i valutu, spojenim ćelijama, ivicama, sortiranjem po više kolona; oba imaju poništavanje svuda, birač boja koji pamti skorašnje i boje *iz dokumenta*, i ARexx port. Nov kod u Objective-C++ na Cairo i HarfBuzz, sa učitavačima otvorenog koda za formule i XLSX | 2026 (MorphOS 3.21, 7. novembar 2026) |
| MorphOS 3.22 | Izdanje samo sa popravkama: bezbednost memorije (use-after-free, čitanje van granica) u Exec-u, Intuition-u, MUI-ju, bibliotekama i drajverima | 2026 |
| MorphOS 3.20 | Pretraga podešavanja po rečima, programi otvaraju tačno jednu stranu panela podešavanja, SMARTDoctor i Smart traka za zdravlje diska, DriveImager (ISO na stik i sa stika), MirrorBackup, Iris Contacts (CalDAV/CardDAV), višestruki izbor pri uređivanju liste, Automator koji upravlja MUI programima, QOI i FLAC datatipovi | 2026 |
| MorphOS 3.16 | Expose (Command+Tab), MagicBeacon obaveštenja i `SendBeacon`, komanda `Quote`, prozori koji blede, Wayfarer kao podrazumevani pregledač | godina za proveru |
| MorphOS 3.12 | Provera pravopisa u svakom MUI polju za tekst, tekst-podsetnik u praznom polju, asinhrono prevlačenje u listama; prečice na F tasterima u Ambient-u i kolona *Comment* koja se pretražuje | godina za proveru |
| MorphOS 3.10 | FlowStudio, LogTool, SVG ikone, korpa, Ssh2FS, CSVViewer, FirstFlight, Calendar klasa | godina za proveru |
| MorphOS 3.0 | Flacapella, Jalapeno, VPDF, Transfer, video sličice u Ambient-u, Slave.mui za niti | 2012 |
| Vesti na morphos-user.com | MorphOS 3.22, MorphUAE 1.3, MBlue 1.0 (nativni Bluetooth), Wayfarer 12 i 13, Iris 1.58, Java 21 i NodeJS, BlueFox 57.4; na forumu se Wordsworth vraća kao WrightType | 2026 |
| morphosjs.org i morphos.praxisjs.org | **Nisu MorphOS.** Dve JavaScript biblioteke sa istim imenom (JSON maper sa OpenAI i Anthropic modulima, i komponente za web interfejs). Nema šta da se uzme: Neo nema AI iz oblaka, a Neo Kit je nativan | 2020 do 2026 |

### Nove ideje za Neo (M8 do M16)

| # | Ideja | Ide u (bez novog programa) | Start meni / ikona i pull-down meni | Inspired by (izvor, platforma, godina) | Srpski aspekt |
| --- | --- | --- | --- | --- | --- |
| M8 | **Pravopis u svakom polju za tekst**: crvena talasasta linija u svakom Neo Kit polju (Quill, Pismo, DreamCatcher, Razgovor, obrasci u Pregledaču, imena fajlova), predlozi na desni klik, *Dodaj u moj rečnik* po profilu, tekst-podsetnik u praznom polju | Neo Kit (jedan servis za sve programe) | Podešavanja › Jezik i pravopis; Uređivanje › Pravopis (F7) u svakom programu; desni klik na reč | MUI provera pravopisa u String polju (MorphOS 3.12); Hunspell (László Németh, 2002) | Srpski na **oba pisma**, **ekavica i ijekavica**, pismo se samo prepoznaje iz teksta; engleski UK i US |
| M9 | **Alati za stranu u Quill-u (Pero)**: sadržaj, obeleživači, unakrsne reference, komentari na margini, fusnote, birač simbola i emodžija, oblici i slike u tekstu, birač boja sa *bojama iz dokumenta* | Quill | Umetni › Sadržaj, Obeleživač, Unakrsna referenca, Komentar, Fusnota, Simbol…, Emodži…; start meni Quill › *Novi zvanični dopis* | PageBasics (BasicWorks, MorphOS, 2026); Wordsworth (Digita, Amiga, rane 1990-e; na MorphOS-u ponovo kao WrightType, 2026); Final Writer (SoftWood, Amiga, 1993) | Šablon **Zvanični dopis** (Broj, Datum, mesto za pečat), srpska slova (Ђ, Љ, Њ, Ћ, Џ i latinična đ, ć, č, ž, š, dž) prva u biraču simbola |
| M10 | **Prikaz Tablica u DreamCatcher tabelama**: DreamCatcher tabele (već planirane po uzoru na MUIbase) dobijaju prikaz *Tablica* sa formulama kompatibilnim sa Excel-om, tipovima ćelija (broj, valuta, datum, vreme, trajanje, procenat, tekst), spojenim ćelijama, ivicama, sortiranjem po više kolona, umetanjem i brisanjem opsega, CSV i XLSX unos i izvoz; velike tablice se jednim klikom nastavljaju u Abakusu (LibreOffice Calc) | DreamCatcher (Abakus ostaje za pune tablice) | Start meni **Tablica** (otvara DreamCatcher u prikazu tablice, kao što *Snaps* otvara Album); Prikaz › Tablica; Tabela › Formula, Sortiraj…, Spoji ćelije; Fajl › Uvezi CSV/XLSX, Izvezi, *Otvori u Abakusu* | CellBasics (BasicWorks, MorphOS, 2026); IronCalc (tabelarni motor u Rust-u, MIT/Apache, 2023); MUIbase (Amiga, 1990-e) | Format dinara (1.234,56 RSD) i srpski datum; gotove tablice *Kućni budžet* i *Spisak gostiju za slavu* |
| M11 | **Pretraga podešavanja i direktni linkovi**: jedno polje za pretragu na vrhu Podešavanja (reči na SR i EN, i reči drugih sistema: *Control Panel*, *Workbench*); svaki program ima *Podešavanja za ovo…* koja otvaraju Podešavanja tačno na njegovoj strani; Neo DOS `PREFS miš skrolovanje` | Podešavanja (korak 699) | Polje za pretragu u Podešavanjima (Ctrl+F); Program › Podešavanja za ovo…; Neo DOS `PREFS` | Pretraga podešavanja i direktne strane panela (MorphOS 3.20, 2026); pretraga u Windows 10 Settings (Microsoft, 2015) | Pretraga nalazi latinicu i ćirilicu, sa i bez kvačica (*misa* nalazi *miša*) |
| M12 | **Zdravlje diska i upis slike na stik**: Domar dobija stranu *Diskovi* (SMART i NVMe zdravlje, temperatura, sati rada, trend), Lampica na Traci kad disk slabi, *Napravi rezervnu kopiju sada* kroz Vremeplov; Ormar Pro: desni klik na `.iso` ili `.img` › *Upiši na USB stik…*, provera posle upisa (SHA256), nikad ne nudi disk sa kog Neo radi | Domar, Ormar Pro, Lampica (K35) | Start meni Alati › Zdravlje diska; Domar › Diskovi; desni klik › Upiši na USB stik…; Neo DOS `DISKHEALTH`, `IMAGE WRITE` | SMARTDoctor i Smart traka, DriveImager (MorphOS 3.20, 2026); smartmontools (2002); balenaEtcher (2016); Rufus (2011) | Obične reči: *disk stari, prekopiraj svoj rad*; za upis sledećeg NBPOS ISO-a za test više ne treba Rufus na Windows-u |
| M13 | **Beleške uz fajlove**: beleška na bilo kom fajlu (Amiga *filenote*), kao kolona *Beleška* u Ormaru Pro, menja se na licu mesta kao datum, Pretraga je pronalazi; čuva se u proširenom atributu pa je kopija zadržava; prekidač *Prikaži skrivene fajlove*; prečice na F tasterima u Ormaru Pro | Ormar Pro, Pretraga, Neo DOS | Desni klik › Beleška…; Prikaz › Kolona Beleška; Prikaz › Skriveni fajlovi; Neo DOS `FILENOTE`, `LIST` pokazuje beleške | AmigaDOS `FILENOTE` (Amiga, 1985); Ambient kolona Comment i F tasteri (MorphOS 3.12), skrivanje dotfajlova (MorphOS 3.20, 2026) | Beleške ćirilicom ili latinicom, pretraga u oba smera |
| M14 | **„Generalka“, izdanje samo sa popravkama**: svako četvrto izdanje Obnove ne donosi nove funkcije, samo popravke: fuzzing svakog čitača fajlova (ISO 9660, DOCX, XLSX, PNG, QOI), Miri i sanitajzeri nad `unsafe` Rust-om, provera redosleda zaključavanja u svakom drajveru; Obnova kaže *Generalka: samo popravke* | Obnova, servis za gradnju | Pomoć › Šta je novo pokazuje *Generalka*; Neo DOS `VER` je imenuje | MorphOS 3.22 (2026); Mac OS X Snow Leopard, „bez novih funkcija“ (Apple, 2009) | Ime: *generalka*, generalna popravka koju je dobijao Jugo ili Zastava |
| M15 | **Quill i Tablica nativno otvaraju kancelarijske fajlove (1.1)**: Quill čita i piše DOCX, ODT i RTF sopstvenim čitačem u Rust-u (zip i XML), Tablica čita i piše ODS i pun XLSX (stilovi, više listova); teški slučajevi i dalje idu kroz LibreOffice i *Pretvori u…* | Quill, DreamCatcher Tablica | Fajl › Otvori (svi formati); Fajl › Snimi kao › DOCX, ODT, RTF, XLSX, ODS | PageBasics i CellBasics (BasicWorks, MorphOS, 2026); ovo je opcija E sa 1.1 kancelarijske liste | Srpski fontovi i oba pisma tačno sačuvani pri snimanju |
| M16 | **Kontakti i kalendari sa sopstvenog servera (1.1)**: kontakti u Pismu i Rokovnik se sinhronizuju kroz CardDAV i CalDAV (Nextcloud, Radicale, mejl provajderi koji to nude), Google nalog nije potreban | Pismo, Rokovnik | Pismo › Kontakti › Dodaj nalog…; Rokovnik › Dodaj kalendar… | Iris Contacts (MorphOS 3.20, 2026); DAVx5 (Android, 2013) | Gotov kalendar srpskih praznika, pravoslavni sa datumima po julijanskom kalendaru |

### Već u Neu (MorphOS potvrđuje pravac)

| MorphOS | Neo |
| --- | --- |
| Expose, Command+Tab (3.16) | Pregled, Win+Tab (EYE-CANDY E21) |
| MagicBeacon i `SendBeacon` (3.16) | Server obaveštenja i `NOTIFY` (korak 227, prvi deo urađen) |
| Automator upravlja MUI programima (3.20, 3.21) | `AUTOMATE` i Lux port u svakom programu (koraci 245 do 250, X7) |
| MirrorBackup (3.20) | Vremeplov (BACKUP.sr.md) |
| Ssh2FS, NetworksFS (3.10, 3.18) | `SSH:`, `SMB:`, `MOUNT` (koraci 222, 245 do 250) |
| Workbench ekran na više monitora, EDID (3.20) | Više monitora (MULTI-MONITOR.sr.md), `GFX EDID` (korak 336) |
| Uređivanje liste sa višestrukim izborom, birač boja sa skorašnjim bojama | Neo Kit K33 i K39 (koraci 617 do 619); M9 dodaje *boje iz dokumenta* |
| QOI datatip (3.20) | QOI slike u snimaču ekrana (SCREEN-RECORDER.md) |
| FirstFlight dobrodošlica (3.10) | Obilazak Prvi koraci (korak 757) |
| Iris pošta, Wayfarer (WebKit) | Pismo, Pregledač (WebKit prvi) |
| Hollywood u FlowStudio-u (3.12) | Neo BASIC u Hollywood stilu (NEO-BASIC.sr.md) |
| Hex editor (3.18) | `HEXDUMP` u Neo DOS-u (korak 81); pun hex editor se ne uzima za 1.0 |
| MBlue, nativni Bluetooth | Bluetooth koraci 627, 628 (1.0) i 731 (1.1) |
| MorphUAE, Java 21 i NodeJS | Arkada Amiga čarobnjak (korak 220) i Linux kutija |
| IFF HAM6 i HAM8 (3.20) | Ostavljeno za posebnu stavku *IFF format* sa vlasnikove liste |

### Koraci 759 do 767

| Korak | Verzija | Rad | Oko |
| --- | --- | --- | --- |
| 759 | 1.0 | M8, pravopis u svakom Neo Kit polju: Hunspell rečnici SR (ćirilica i latinica, ekavica i ijekavica) i EN (UK, US), pismo se samo prepoznaje, predlozi na desni klik, rečnik po profilu, tekst-podsetnik | 1,5 č-m |
| 760 | 1.0 | M9, alati za stranu u Quill-u: sadržaj, obeleživači, unakrsne reference, komentari, fusnote, birač simbola i emodžija, oblici, boje iz dokumenta, šablon *Zvanični dopis*, Lux komande za sve to | 2,5 č-m |
| 761 | 1.0 | M10, prikaz Tablica u DreamCatcher tabelama na IronCalc-u: formule, tipovi ćelija, spojene ćelije, ivice, sortiranje po više kolona, CSV i XLSX unos i izvoz, *Otvori u Abakusu*, stavka *Tablica* u start meniju, Lux komande | 3 č-m |
| 762 | 1.0 | M11, pretraga Podešavanja (SR, EN, reči drugih sistema, sa i bez kvačica) i direktni linkovi *Podešavanja za ovo…*, Neo DOS `PREFS <reči>` | 1 č-m |
| 763 | 1.0 | M12, zdravlje diska u Domaru (SMART, NVMe), Lampica na Traci, *Upiši na USB stik…* sa SHA256 proverom, `DISKHEALTH`, `IMAGE WRITE`; prvo x86_64 (ARM stub) | 1,5 č-m |
| 764 | 1.0 | M13, beleške uz fajlove (prošireni atribut, kolona Beleška, izmena na licu mesta, Pretraga), *Skriveni fajlovi*, F tasteri u Ormaru Pro, `FILENOTE` | 1 č-m |
| 765 | 1.0 | M14, ritam *Generalke*: fuzzing svakog čitača fajlova, Miri i sanitajzeri u CI, oznaka u Obnovi i `VER` | 0,5 č-m |
| 766 | 1.1 | M15, Quill DOCX, ODT i RTF i Tablica ODS i pun XLSX nativno (opcija E sa 1.1 kancelarijske liste, sada sa brojem koraka) | 8 č-m |
| 767 | 1.1 | M16, CardDAV i CalDAV u Pismu i Rokovniku, kalendar srpskih praznika | 1,5 č-m |

Oko **11 čovek-meseci** u 1.0 (koraci 759 do 765) i **9,5 čovek-meseci** u 1.1 (766, 767). Sa MorphOS delom od 28. novembra (koraci 215 do 221, oko 9 č-m), MorphOS sada Neu daje oko 29,5 č-m planiranog rada. Samo dokumentacija, ništa nije kodirano.

### OS funkcije iz cele istorije MorphOS-a (M17 do M24, dodato 16. decembra 2026)

Vlasnik je istog dana tražio da pogledamo i dalje od programa, **OS funkcije** svakog izdanja MorphOS-a, da li smo nešto propustili. Pročitali smo release notes od 2.0 do 2.7 i od 3.1 do 3.22 (3.1, 3.3, 3.5, 3.7 i 3.9 imaju samo popravke). Većina onoga što je MorphOS dodao već je u planu Nea (tabela iznad); ovih osam nije:

| # | Ideja | Ide u (bez novog programa) | Start meni / ikona i pull-down meni | Inspired by (izvor, platforma, godina) | Srpski aspekt |
| --- | --- | --- | --- | --- | --- |
| M17 | **Zaključan ekran sa lozinkom**: **Win+Shift+L** odmah zaključava sto; i posle čuvara ekrana, pri zatvaranju poklopca laptopa i iz Neo menija; lozinka ili PIN korisnika po profilu; obaveštenja sakrivena dok je zaključano; profil Dečja soba može bez zaključavanja. **Win+L ostaje za promenu izgleda** (izbor vlasnika, 16. decembar 2026): izgled se menja često, zaključavanje treba ređe, pa ono dobija dužu kombinaciju | Radni sto, Podešavanja › Korisnici, Brava | Neo meni › Zaključaj (Win+Shift+L); Podešavanja › Korisnici › Zaključaj ekran; Neo DOS `LOCK` | Password Lock i prečica Lock Screen u IControl-u (MorphOS 3.4); Win+L (Windows XP, 2001), ovde na Win+Shift+L | Dijana spava na svom ćebetu na zaključanom ekranu; *Zaključano* / *Закључано* pismom profila |
| M18 | **Pauziraj program**: desni klik na program na Traci ili u Domaru › *Pauziraj*, i program ne troši procesor dok ne kažeš *Nastavi*; za dug render, igru iza sastanka ili program koji je podivljao; Traka pokazuje mali znak pauze | Domar, Traka, Neo DOS | Domar › Program › Pauziraj / Nastavi; desni klik na dugme na Traci; Neo DOS `FREEZE`, `THAW` | `Freeze` (MorphOS 2.1); `SIGSTOP` i `SIGCONT` (Unix, 1980-e) | Obične reči: *Pauziraj*, *Nastavi* |
| M19 | **Skripte koje se pokreću na događaj**: Neo DOS skripte u `S:` same se pokreću kad se nešto desi: `S:Network-Up` kad mreža proradi, `S:Stick-In` kad se utakne USB stik, `S:Blank` kad krene čuvar ekrana, `S:Battery-Low`, `S:Shutdown`; uređuju se i pale i gase u Uređivaču pokretanja, sa sekundama koje svaka košta | Neo DOS, Uređivač pokretanja (koraci 233 do 244) | Podešavanja › Start › Skripte za događaje; Neo DOS `EVENTS` ih izlistava | `S:user-network-startup` i DOS skripte čuvara ekrana (MorphOS 3.4); `S:User-Startup` (AmigaOS, 1985); NetworkManager dispatcher skripte (Linux, 2000-e) | Gotov primer: stik sa imenom NEO-TEST nudi *Osveži Neo sa fleša* (INSTALL UPDATE FLASH) |
| M20 | **Svaki tekst na ekranu može da se kopira**: prevuci preko bilo kog teksta u bilo kom prozoru (greška, dijalog, O programu, natpis, obaveštenje) i kopiraj ga; *Kopiraj celu poruku* uz svaku grešku | Neo Kit (svaki program) | Desni klik › Kopiraj, Kopiraj celu poruku; Ctrl+C | `MUIA_Text_Marking` za obeležavanje i kopiranje bilo kog teksta (MorphOS 3.4) | *Kopiraj kao latinicu* / *Kopiraj kao ćirilicu* na svakom tekstu |
| M21 | **Arhive kao fascikle**: ZIP, 7z, TAR, LHA, LZX i ADF se u Ormaru Pro otvaraju kao fascikla: pogledaj unutra, izvuci fajl prevlačenjem, pretraži unutra; *Raspakuj ovde* i *Spakuj u ZIP* na desni klik; prvo samo čitanje, pisanje ZIP-a kasnije | Ormar Pro, Pretraga, Neo DOS | Desni klik › Otvori kao fasciklu, Raspakuj ovde, Spakuj u ZIP; Neo DOS `CD` u arhivu | Pregled arhiva u Ambient-u (MorphOS 2.0), xadfs (MorphOS); xadmaster (Amiga, 1998); kompresovane fascikle (Windows XP, 2001) | Stare jugoslovenske arhive sa YUSCII imenima fajlova izlaze sa pravim č, ć, ž, š, đ (postojeći `CHARSETCONVERT`) |
| M22 | **`neo:` linkovi**: link u Pomoći, Quill dokumentu, DreamCatcher belešci ili Pismu koji otvara stranu Podešavanja (`neo:prefs/mouse`), fasciklu (`neo:cabinet/DH1:Work`) ili Neo DOS komandu (uvek uz pitanje pre pokretanja); link gadžet (K36) ih poznaje | Neo Kit link gadžet, Pomoć, Podešavanja | Desni klik na bilo koju stranu Podešavanja ili fasciklu › Kopiraj link; strane Pomoći ih koriste | MUI Hyperlink klasa sa `amigados:` i `workbench:` linkovima (MorphOS 2.7) | Pomoć na srpskom vodi pravo na podešavanje, bez *idi na… pa na…* |
| M23 | **Jedna tastatura i miš za dva računara (1.1)**: miš pređe preko ivice ekrana na sledeći računar na stolu (Neo, Windows, macOS, Linux), klipbord ide sa njim; **Wake-on-LAN** budi drugi računar iz Merača | Podešavanja › Uređaji, Merač | Podešavanja › Uređaji › Deljena tastatura i miš; Merač › Mreža › Probudi računar; Neo DOS `WAKEONLAN` | Synergy klijent i server (MorphOS 3.6 i 3.8); Input Leap (otvoren kod, 2021); `WakeOnLAN` (MorphOS 2.3) | Vlasnikov slučaj: WRX80 test PC i laptop na istom stolu |
| M24 | **Snimač makroa (1.1)**: *Snimi* u bilo kom Neo programu zapisuje šta radiš kao Lux skriptu (ili Neo BASIC), *Pusti* to ponavlja, skripta se menja, snima, stavlja na Traku ili vezuje za taster | Neo Kit, Lux port, Neo BASIC | Program › Makro › Snimi, Stani, Pusti; Neo DOS `MACRO` | Lua snimač makroa u Scribble-u (MorphOS 3.8); ARexx makroi (Amiga, 1987) | Gotovi makroi u Quill-u: *Prebaci dokument u ćirilicu*, *Ispravi navodnike u „srpske“* |

**Izbor vlasnika (M17, 16. decembar 2026):** *„Win+L ostaje promena izgleda, a kompleksnija kombinacija je ređe potrebni lock.“* Win+L i dalje menja izglede kao danas, a zaključavanje je **Win+Shift+L**; strana *Ako dolaziš sa Windows-a* i Neo meni to kažu. Vlasnik je istog dana usvojio M8 do M24.

| Korak | Verzija | Rad | Oko |
| --- | --- | --- | --- |
| 768 | 1.0 | M17, zaključan ekran: lozinka ili PIN po profilu, Win+Shift+L (Win+L ostaje za izglede), poklopac i čuvar ekrana, sakrivena obaveštenja, Dijana spava | 1 č-m |
| 769 | 1.0 | M18, pauziraj i nastavi program (Domar, Traka, `FREEZE`, `THAW`) | 0,5 č-m |
| 770 | 1.0 | M19, skripte za događaje u `S:` (mreža, stik, čuvar ekrana, slaba baterija, gašenje), strana u Uređivaču pokretanja, `EVENTS` | 1 č-m |
| 771 | 1.0 | M20, svaki tekst na ekranu se obeležava i kopira, *Kopiraj celu poruku*, kopiranje kao latinica ili ćirilica | 0,5 č-m |
| 772 | 1.0 | M21, arhive kao fascikle u Ormaru Pro (samo čitanje), *Raspakuj ovde*, *Spakuj u ZIP* | 1,5 č-m |
| 773 | 1.0 | M22, `neo:` linkovi za strane Podešavanja, fascikle i Neo DOS komande, *Kopiraj link* | 0,5 č-m |
| 774 | 1.1 | M23, deljena tastatura i miš (Input Leap protokol) i Wake-on-LAN | 1,5 č-m |
| 775 | 1.1 | M24, snimač makroa u svakom Neo programu (Lux skripta, Neo BASIC) | 2 č-m |

Deo o OS funkcijama dodaje oko **5 č-m** u 1.0 (768 do 773) i **3,5 č-m** u 1.1 (774, 775). Sa delom o programima iznad, ceo ovaj pregled MorphOS-a je oko **16 č-m u 1.0** i **13 č-m u 1.1**. Komande i sistemska rešenja slede ispod.

### Komande i sistemska rešenja iz MorphOS-a (dodato 16. decembra 2026)

Na vlasnikovu dopunu (*„mislio sam i na OS koncepte, komande, rešenja“*), komande i unutrašnja rešenja svih izdanja, preko onoga što je [NEO-DOS.sr.md](NEO-DOS.sr.md) D7 do D11 već uzeo:

| # | Komanda ili rešenje | Šta radi u Neu | Inspired by (izvor, platforma, godina) | Srpski aspekt |
| --- | --- | --- | --- | --- |
| D12 | `HASH` | `HASH neo.iso SHA256` ispisuje zbir; `HASH CHECK SHA256SUMS` proverava svaki fajl sa spiska i kaže rečima *ispravan* ili *izmenjen*. Svaki NBPOS ISO dolazi sa SHA256 zbirovima, pa tester proverava stik u samom Neu | `OFHash` (MorphOS 3.20, 2026); `sha256sum` (GNU coreutils, 2002) | Poruke *ispravan* / *izmenjen* |
| D13 | `TIMEIT` | `TIMEIT COPY big.iso USB0:` pokreće komandu i kaže koliko je trajala | `Time` (MorphOS 2.3); `time` (Unix, 1970-e) | |
| D14 | `NEWER` | `IF NEWER a b` za skripte: da li je jedan fajl noviji (po datumu ili po `$VER`) od drugog | `Newer` (MorphOS 3.6, `FILEDATES` u 3.8) | |
| D15 | `PATHPART` | Deli i spaja imena u skriptama: `PATHPART FILE DH1:Work/a.txt` daje `a.txt` | `PathPart` (MorphOS 3.2) | |
| D16 | `TEE` | Pokreće komandu, pokazuje njen izlaz i istovremeno ga piše u fajl: `TEE RAM:log.txt BOOTLOG` | `Clone` (MorphOS 3.4); `tee` (Unix, 1970-e) | |
| D17 | `REQUESTSTRING`, `REQUESTCHOICE` | Skripta pita za red teksta ili izbor u malom Neo Kit prozoru, odgovor ide u `ENV:` | `RequestString`, `RequestChoice` (MorphOS 3.20; AmigaOS 3.x) | Dugmad *Da / Ne* na jeziku profila |
| D18 | `WAITFOR` | `WAITFOR VOLUME USB0:`, `WAITFOR NETWORK`, `WAITFOR PROGRAM Quill`: skripta čeka disk, mrežu ili program, sa vremenskim ograničenjem | `WaitForLib`, `WaitForNotification` (MorphOS 3.4, 3.10) | |
| D19 | `BATTERY`, `NETSTAT`, `QUOTE` | Baterija rečima i u procentima; otvorene mrežne veze po programu; navodnici oko teksta za ljusku, URL ili JSON | `C/Battery` (MorphOS 3.0), `NetStat` (MorphOS 3.2), `Quote` (MorphOS 3.16) | |
| S1 | **TLSF alokator u Tvrđavi** | Memorija za drajvere, zvuk i kompozitor dolazi iz TLSF alokatora: zauzimanje i oslobađanje u ograničenom, stalnom vremenu, pa zvuk i slika nikad ne zastanu zbog memorije | TLSF sistem memorije (MorphOS 2.0); TLSF (Masmano i drugi, 2004) | |
| S2 | **Jedan interfejs za senzore (1.1)** | Senzor svetla, akcelerometar, poklopac laptopa, ventilatori i temperature, gejmpadovi iza jednog Neo interfejsa: osvetljenje prati sobu, ekran se okreće sa tabletom, Arkada vidi svaki gejmpad isto | `sensors.library` (MorphOS 3.2) | |

| Korak | Verzija | Rad | Oko |
| --- | --- | --- | --- |
| 776 | 1.0 | D12 do D19, Neo DOS komande `HASH`, `TIMEIT`, `NEWER`, `PATHPART`, `TEE`, `REQUESTSTRING`, `REQUESTCHOICE`, `WAITFOR`, `BATTERY`, `NETSTAT`, `QUOTE` (prvo x86_64, ARM stub) | 1 č-m |
| 777 | 1.0 | S1, TLSF alokator za delove Tvrđave koji rade u realnom vremenu (drajveri, zvuk, kompozitor), sa testom vremena u CI | 1 č-m |
| 778 | 1.1 | S2, jedan interfejs za senzore i prvi korisnici (osvetljenje, okretanje ekrana, gejmpadovi u Arkadi) | 1,5 č-m |

### U rasporedu kodiranja

Vlasnik je 16. decembra 2026 usvojio M8 do M24, D12 do D19, S1 i S2 i tražio ih u rasporedu kodiranja. Idu uz delove koje proširuju, ne kao blok na kraju:

| Kada | Koraci | Zašto tada |
| --- | --- | --- |
| Sledeće runde kodiranja (malo, na kodu koji postoji) | 776 komande, 765 *Generalka* fuzzing u CI, 763 zdravlje diska i *Upiši na USB stik…* (USB diskovi iz koraka 526 su gotovi), 769 `FREEZE`/`THAW` | Neo DOS, USB i zadaci već rade na ISO-u; `HASH` i *Upiši na USB stik* pomažu svaki test ISO-a |
| Sa grupom 2, ISO prekretnicom (sto, Neo Kit, Podešavanja) | 771 kopiranje svakog teksta, 768 zaključan ekran, 773 `neo:` linkovi, 762 pretraga Podešavanja (uz 699), 770 skripte za događaje (uz Uređivač pokretanja), 759 pravopis (uz Neo Kit polja) | Delovi su Neo Kit-a, stola i Podešavanja, koji se grade u toj grupi |
| Sa Ormarom Pro, Quill-om i DreamCatcher-om (grupa 5) | 764 beleške uz fajlove, 772 arhive kao fascikle, 760 alati za stranu u Quill-u, 761 Tablica | Svaki proširuje svoj program kad se taj program kodira |
| Sa prelaskom na Genode na seL4 | 777 TLSF | Pripada putanjama memorije u kernelu |
| 1.1 | 766, 767, 774, 775, 778 | Posle 1.0, redom za 1.1 |

Ukupno pregled MorphOS-a je oko **18 č-m u 1.0** (759 do 765, 768 do 773, 776, 777) i **14,5 č-m u 1.1** (766, 767, 774, 775, 778). Sledeći slobodan korak: 787 (779 do 785 su Sculpt OS koraci iz docs/SCULPT; 786 je ispod).

### Udaljeni sto: VNC server i RDP klijent (1.1, korak 786, dodato 16. decembra 2026)

Vlasnik je izabrao (16. decembar 2026): *„VNC server, RDesktop: stavi u 1.1.“*

| # | Ideja | Ide u (bez novog programa) | Start meni / ikona i pull-down meni | Inspired by (izvor, platforma, godina) | Srpski aspekt |
| --- | --- | --- | --- | --- | --- |
| M25 | **Udaljeni sto u oba smera**: **VNC server** da drugi računar (ili telefon) vidi i pomogne na ovom Neo stolu, podrazumevano ugašen, samo u kućnoj mreži dok korisnik ne dozvoli više, lozinka i Lampica na Traci dok neko gleda, *Samo gledanje* ili *Dozvoli upravljanje*; i **RDP i VNC klijent** koji otvara Windows PC ili drugi računar u običnom Neo prozoru (klipbord, fajlovi prevlačenjem, zvuk) | Prozor u moj Neo (korak 355), Podešavanja › Deljenje, Ormar Pro za fajlove | Podešavanja › Deljenje › Dozvoli da neko vidi moj sto; start meni Mreža › Udaljeni sto…; Neo DOS `VNCSERVER ON`, `REMOTE <host>` | VNCServer (MorphOS 3.6), RDesktop i RDesktopGui (MorphOS 3.2, 3.4); RFB/VNC (Olivetti and Oracle Research Lab, 1998); FreeRDP (2009); KRDC i Remmina (Linux) | Pomozi roditeljima ili baki sa svog računara: dugme *Pomozi mi* šalje jednokratni kod umesto adrese |

| Korak | Verzija | Rad | Oko |
| --- | --- | --- | --- |
| 786 | 1.1 | M25, VNC server (po uzoru na wayvnc, podrazumevano ugašen, lozinka, Lampica, gledanje ili upravljanje, jednokratni kod *Pomozi mi*) i RDP/VNC klijent u Neo prozoru (FreeRDP, LibVNCClient), klipbord i prevlačenje fajlova; prvo x86_64 (ARM stub) | 2 č-m |

Vidi i [ATARI.sr.md](ATARI.sr.md), [FEATURES.sr.md](FEATURES.sr.md), [AMIGA.sr.md](AMIGA.sr.md), [GAMES.sr.md](GAMES.sr.md), [NETWORK-DATA.sr.md](NETWORK-DATA.sr.md).

## Kod: koraci 776, 769 i 773 (17. decembar 2026)

| Korak | Šta radi | Još ne |
| --- | --- | --- |
| 776 | Neo DOS `HASH <fajl> [SHA256|CRC32]`, `TIMEIT <naredba>`, `NEWER <a> <b>` (postavlja `newer` na 1 ili 0), `PATHPART DIR|FILE|BASE|EXT|VOLUME <putanja>`, `TEE <fajl> <naredba>` (ispis na ekranu i u fajlu, preko hvatanja u `neo-rt`), `REQUESTSTRING "<pitanje>" [VAR=] [DEFAULT=]`, `REQUESTCHOICE "<naslov>" "<tekst>" "<a|b|c>" [VAR=]` (broj ili prva slova), `WAITFOR <fajl> [TIMEOUT=]`, `BATTERY`, `NETSTAT`, `QUOTE <tekst>` (`*"` i `**` na AmigaDOS način) | `BATTERY` još ništa ne čita (ACPI metode baterije traže AML); `NETSTAT` nema veze da navede do TCP-a (korak 276); pitanja su tekst u Neo DOS-u, Neo Kit prozor stiže sa pitanjima radnog stola |
| 769 | `FREEZE <zadatak|ime>` i `THAW <zadatak|ime>` (PAUSE i RESUME iz koraka 206 i 207, sada i po imenu programa), samo `FREEZE` navodi zamrznute; Neo › *Zamrzni program (FREEZE)* | Dugme u Domaru i na Traci |
| 773 | `neo:` linkovi otkucani sami ili sa `OPEN`: `neo:prefs/<reč>`, `neo:dos/<naredba>` (`+` i `%20` za razmak), `neo:folder/<disk:putanja>`, `neo:help/<tema>`; `LINK <naredba>`, `LINK PREFS <reč>`, `LINK FOLDER <putanja>` prave link; Neo › *Alati › Napravi link (LINK)* | *Kopiraj link* u Podešavanjima i Ormaru (klipbord), linkovi na klik u Quill-u i Pismu |

Inspirisano: MorphOS 2.0 do 3.20 (2008 do 2025), AmigaDOS 3.1 `PATHPART`, `REQUESTSTRING`, `REQUESTCHOICE` (1994), Unix `tee` (1974) i `time` (1971), Windows `ms-settings:` linkovi (2015).

## Kod: koraci 762 i 764 (17. decembar 2026)

| Korak | Urađeno | Još nije |
| --- | --- | --- |
| 762 | `PREFS <reči>`: svaka reč mora da se poklopi, na srpskom ili engleskom, sa ili bez č ć š ž đ; 30 reči drugih sistema (Windows *control panel*, *wallpaper*, *ease of access*, Mac *appearance*, *universal access*, AmigaOS *screenmode*, *locale*, *wbstartup*, srpski Windows *pozadina*, *bežična* ...) kažu koju Neo reč znače; linkovi `neo:prefs/<reč>` (korak 773) su direktni linkovi | Polje za pretragu u grafičkom prozoru Podešavanja (Neo Kit, koraci 617 do 619), *Podešavanja za ovo…* u meniju desnog klika |
| 764 | `FILENOTE <fajl> "<beleška>"`, `FILENOTE <fajl>`, `FILENOTE <fajl> ""`, `FILENOTE LIST`, `FILENOTE FIND <reč>`; `DIR` pokazuje belešku ispod fajla; čuva se u `DH0:filenotes` | Pravi prošireni atribut u diskfs-u (beleška još ne prati `COPY` ni `RENAME`), kolona Beleška i *Skriveni fajlovi* u Ormaru Pro (još nije kodiran) |

Inspirisano: FILENOTE (AmigaDOS, 1985), kolona Comment u Ambient-u (MorphOS), pretraga Windows Settings (2015) i macOS System Settings (2022). Test lista: REAL-PC-TEST 4bi.

## Kod: koraci 772, 763 i 765 (17. decembar 2026)

| Korak | Urađeno | Još nije |
| --- | --- | --- |
| 772 | neo-zip.library (alias xadmaster.library): ZIP čitanje (stored i deflate, provera CRC-32), pisanje (stored i deflate, drugi deo koraka 772); `ZIP LIST`, `ZIP TYPE`, `UNPACK [TO]`, `PACK <fascikla/ ili obrazac>`; imena ne mogu da izađu iz fascikle | Arhive kao fascikle u Ormaru Pro i Fioci, LhA, 7z, tar.gz; arhive preko 2 MB |
| 763 | `DISKHEALTH`: zdravstveni dnevnik NVMe diska (temperatura, potrošeno od veka, rezerva, sati, paljenja, gašenja bez reda, greške medija) i presuda jednostavnim rečima; kernel čuva admin red za to (HW poziv 41) | SATA SMART preko AHCI, strana Diskovi u Domaru, Lampica, kretanje kroz vreme, `IMAGE WRITE` na stik (pisanje na USB stikove prvo traži sigurnosne provere Instalera) |
| 765 | *Generalka* provere u CI: testovi na hostu koji hiljade oštećenih ulaza daju svakom čitaču fajlova koji Neo ima u biblioteci (ISO 9660/Joliet, ZIP i inflate, WAV zaglavlje i markeri, kodne strane); našli su i popravili pad na prekratkom ISO zapisu fascikle; `VER` kaže vrstu izdanja | Miri i sanitajzeri (traže nightly alat u CI), čitači DOCX/XLSX/PNG/QOI (još nisu kodirani), oznaka u Obnovi |

Inspirisano: xadmaster.library (Amiga, 1998), SMARTDoctor (MorphOS 3.20, 2026), smartmontools (2002), MorphOS 3.22 i Snow Leopard (izdanja samo sa popravkama). Test lista: REAL-PC-TEST 4bj.

## Kod: korak 770 (17. decembar 2026)

| Korak | Urađeno | Još nije |
| --- | --- | --- |
| 770 | Skripte događaja `DH0:s/on-start`, `on-network` (prvi put kad NTP ili ROUTE nađu mrežu), `on-stick` (montiran stik), `on-shutdown` (ENDCLI ili gašenje); `EVENTS` ih izlistava, `EVENTS TEST <događaj>`, `EVENTS OFF` / `ON` | Slaba baterija (čeka čitanje baterije), stik uključen bez MOUNT-a, strana Startup Editor u Podešavanjima |

Inspirisano: WBStartup i Startup Editor (MorphOS), udev pravila (Linux), Folder Actions (Mac OS 9, 1999). Test lista: REAL-PC-TEST 4bk.

## Kod: koraci 768, 771 i 777 (17. decembar 2026)

| Korak | Urađeno | Još nije |
| --- | --- | --- |
| 768 | Zaključan ekran na **Win+Shift+L** i `ZAKLJUCAJ` (EN `LOCK`): sat, Dijana spava, obaveštenja skrivena; `LOCK PIN <pin>` čuva samo SHA-256 u `ENVARC:lockpin`; kernel uzima svaki taster dok je zaključano, pa nijedan program ne vidi PIN; 30 s čekanja posle pet pogrešnih pokušaja (HW poziv 43) | Lozinka po profilu (profili su 1.1), poklopac i čuvar ekrana, Neo Kit prozor za PIN |
| 771 | Ostava u kernelu (64 KiB, HW poziv 44): `OSTAVA`, `OSTAVA <tekst>`, `CLIP LAST` (ceo izlaz poslednje naredbe), `CLIP LATIN` / `CLIP CYRILLIC`, `CLIP SAVE` / `LOAD`; u terminalu klik bira red, drugi klik raspon, Ctrl+V ga kuca | Biranje u svakom Neo Kit polju i prozoru, *Kopiraj celu poruku* u dijalozima |
| 777 | TLSF u Tvrđavi (`fortress/src/mem/tlsf.rs`): O(1) uzimanje i vraćanje iz bazena od 2 MiB za realno vreme; bafer zvučnog klipa (HW poziv 40) dolazi iz njega; samoprovera pri startu (512 blokova x 8 krugova) poredi najgore vreme sa kernelovim heap-om | Drajveri i kompozitor na njemu; merenje vremena kao poseban CI posao |

Inspirisano: MorphOS zaključan ekran i clipboard.device (MorphOS 3.x), TLSF (M. Masmano i drugi, 2004). Test lista: REAL-PC-TEST 4bq.
