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

Vidi i [FEATURES.sr.md](FEATURES.sr.md), [AMIGA.sr.md](AMIGA.sr.md), [GAMES.sr.md](GAMES.sr.md), [NETWORK-DATA.sr.md](NETWORK-DATA.sr.md).
