# MorphOS: ideje vredne preuzimanja

[English](MORPHOS.md) · **Srpski** · Plan, 28. novembar 2026.

**MorphOS** (prva javna izdanja od 2000, redovna izdanja od 2002. na PowerPC Mac-ovima i Pegasos pločama) je sistem u Amiga duhu koji je sačuvao Amiga osećaj i učinio ga brzim i modernim: radna površina *Ambient*, MUI programi, brzo pokretanje i miran, dosledan izgled. NBPOS već mnogo uzima od Amige ([AMIGA.sr.md](AMIGA.sr.md)); ova strana navodi sedam svakodnevnih pogodnosti koje korisnici MorphOS-a vole. Sve ovde je **[lite]**: samo softver, na običnim x86_64 i ARM računarima, Neo hardver nije potreban.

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
| 216 | Traka putanje u Ormaru Pro, sa spuštanjem za premeštanje i menijima suseda |
| 217 | Meniji na dugmićima svakog Neo Kit prozora; isti meni na naslovnoj traci |
| 218 | Isečci: istorija ostave na Traci, kačenje, izuzimanje Ključara, pravilo Dečje sobe |
| 219 | Emulacija u prozoru: režim prozora i oštro uvećanje piksela za svaki emulator u Arkadi, Neo + Enter |
| 220 | Arkada čarobnjak za Amigu: nalaženje ROM-ova (Amiga Forever, AROS ROM), podešavanje Workbench-a sa korisnikovih diskova, uvoz WHDLoad foldera, jedna kutija u Arkadi |
| 221 | Disk kao fajl: sirove slike u `DEVS:Diskovi/` iza Brave, rezervna kopija i vraćanje uz potvrdu sa imenom diska |

Oko **9 čovek-meseci**: montiranje slika 1,5, traka putanje 0,5, meniji na dugmićima 1, Isečci 1, emulacija u prozoru 1, čarobnjak za Amigu 2,5, disk kao fajl 1,5. Svaki korak sa testom pokretanja ili testom snimka ekrana.

## Drugi Amiga putevi: p.OS, Amithlon i Amiga Anywhere (dodato 29. novembra 2026)

MorphOS je bio jedan od nekoliko pokušaja oko 2000. da se Amiga ponese dalje. Tri druga nisu uspela kao proizvodi, ali su ostavila dobre ideje. NBPOS od svakog uzima po jednu konkretnu stvar. Sve tri su **[lite]**.

### p.OS (proDAD, 1996 do 1998)

**Istorija.** p.OS je bio nov operativni sistem za Amigu nemačke firme proDAD, prikazan 1996. i 1997. Prvo je radio na 68k Amigama i pisan je da bude prenosiv (planirani su PowerPC i drugi procesori; ovo i tačne datume treba proveriti). Imao je nov API zasnovan na objektima, sopstvenu radnu površinu i sloj saglasnosti za AmigaOS programe. Razvoj je stao kada je Gateway kupio Amigu i izabrao drugi put (detalj treba proveriti). PowerPC Amige tog vremena koristile su PowerUP (phase5, 1997) i WarpOS (Haage & Partner, 1998) uz AmigaOS, ne p.OS.

**Šta je radilo dobro.** Dok je AmigaOS verovao svakom programu da vrati ono što je uzeo, p.OS je **pratio resurse**: memorija, otvoreni fajlovi, zaključavanja, prozori i portovi pripadali su zadatku i oslobađali se kad se zadatak završi ili sruši. API je bio zasnovan na objektima i verzionisan, a saglasnost sa starim programima planirana od prvog dana, a ne dodata kasnije.

**Šta NBPOS uzima.** **P1, Pospremanje posle programa:** Tvrđava već oslobađa memoriju i fajlove kad se program završi; NBPOS ide dalje i vraća i ono što živi na površini i u servisima: ikone na Traci, pločice, unose u Isečcima, Exec-N portove za poruke, `ASSIGN`-ove koje je program napravio, privremene `ENV:` vrednosti, tajmere i pravila Plumber-a. Domar prikaže red „Pospremljeno posle Pera: 3 porta, 1 ikona na Traci, 12 MB", a Neo DOS `TASKS` pokazuje šta svaki program drži. Inspirisano: praćenje resursa u p.OS-u (proDAD, Amiga, 1996; detalj treba proveriti). Viđeno i u: čišćenje procesa u Unix-u (1970-te), BeOS aplikacioni server (1995).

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
| 351 | P1, Pospremanje posle programa: vlasništvo nad ikonama na Traci, pločicama, unosima u Isečcima, portovima, assign-ovima, privremenim `ENV:` vrednostima, tajmerima i pravilima Plumber-a; pospremanje na izlazu i pri padu; red u Domaru i detalji u `TASKS`; test pada |
| 352 | P2, klasična sesija iz menija za pokretanje: sačuvane Arkadne kutije u meniju za pokretanje, minimalno pokretanje, emulator preko celog ekrana sa JIT-om, bsdsocket most, deljeni folder, zvuk, povratak u meni za pokretanje |
| 353 | P3, Neo Anywhere okruženje: WebAssembly sa WASI-jem (Wasmtime), prevođenje unapred pri instalaciji sa kešom, pravila Brave po programu, test na x86_64 i na ARM-u |
| 354 | P3, Neo Anywhere pakovanje: pločice, igre iz Dečje sobe i prevedeni Neo BASIC programi kao `.wasm` paketi, jedan fajl za oba procesora, demo u pregledaču |

Oko **12 čovek-meseci**: Pospremanje 4, klasična sesija 3, Neo Anywhere okruženje 3, pakovanje 2. Sa Atari delom: koraci 345 do 354, oko 29 čovek-meseci.

Vidi i [ATARI.sr.md](ATARI.sr.md), [FEATURES.sr.md](FEATURES.sr.md), [AMIGA.sr.md](AMIGA.sr.md), [GAMES.sr.md](GAMES.sr.md), [NETWORK-DATA.sr.md](NETWORK-DATA.sr.md).
