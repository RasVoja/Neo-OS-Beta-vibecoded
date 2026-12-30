# Meniji iz Amiga sveta: istraživanje za Neo menije

[English](MENU-AMIGA-RESEARCH.md) · **Srpski** · Istraživanje, 23. decembar 2026; koraci 950 do 959 dodati istog dana posle vlasnikovog odgovora (odeljak 5). Samo docs, kod nije menjan.

Vlasnik (23. decembar 2026): *"user dopune menija nisu loša ideja, vidi amiga magic menu 2.x i 3.x github aminet, preuzmi shadow, custom i pop up menus i sve što ima smisla, čitaj readme i github kod. Vidi VisualPrefs i NewIcons."*

NBPOS već ima meni na desni klik (korak 613, prvi deo urađen) i traku menija gore (korak 614, prvi deo urađen); oba crta `user/display`. Sve ispod bi raslo na ta dva, plus Prefs (korak 699) i `neo-ui.library` (korak 696), po pravilu "dopuni program pre nego što dodaš novi" i pravilu modularnosti (deljeni kod u `LIBS:`, podešavanja u `ENVARC:`).

## 1. Šta je pročitano

| Program | Pročitana verzija | Autori | Licenca | Izvor | Pročitano |
| --- | --- | --- | --- | --- | --- |
| **MagicMenu 2.x** | 2.35 (20. mart 2002, poslednja 2.x) | Martin Korndörfer, Olaf Barthel, Stephan Rupprecht, Jens Langner | **GPL-2.0-or-later** (otvoren 1. juna 2009) | [github.com/jens-maus/magicmenu](https://github.com/jens-maus/magicmenu), [Aminet util/wb/MagicMenu_2.35](https://aminet.net/package/util/wb/MagicMenu_2.35), [SourceForge](https://sourceforge.net/projects/magicmenu/) | `COPYING`, `src/prefs.h`, `docu/MagicMenu.guide` (sve strane podešavanja), `ChangeLog` |
| **MagicMenu 3.x** | 3.0 (22. jul 2026), 3.1 (15. avgust 2026) | isti, plus Jan Zahurancik (AmiKit) | **GPL-2.0-or-later** | [github.com/AmiKit/MagicMenu](https://github.com/AmiKit/MagicMenu), [Aminet util/wb/MagicMenu_3.1](http://generic.aminet.net/package/util/wb/MagicMenu_3.1), [amiga-news.de](https://www.amiga-news.de/en/news/AN-2026-08-00086-EN.html) | `LICENSE`, `README.md` |
| **popupmenu.library** (iskačući meniji) | 10.11 (2026, amigazen project); 10.10 od autora | Henrik Isaksson (1996-2002), amigazen project | **BSD-2-Clause** (autor je dozvolio "bilo koju licencu" kad je dao izvor AROS-u) | [github.com/amigazen/popupmenu.library](https://github.com/amigazen/popupmenu.library); i u AROS-u `workbench/libs/popupmenu` | `LICENSE.md`, `README.md`, `CHANGELOG.md`, `PM_` oznake u `SDK/` |
| **ToolsMenu** (sopstvene stavke korisnika) | 1.11.4 (27. septembar 2024) | Kim Fastrup Larsen | nije navedena na Aminet-u | ceo izvor u arhivi | [Aminet readme](https://se.aminet.net/util/cdity/ToolsMenu.readme) |
| **MyMenu** | 1.0 (8. mart 1998) | Ralf Stecher | nije navedena | izvor u arhivi | [Aminet](https://mos.aminet.net/package/util/wb/MyMenu) |
| **WBMenuEditor** (uređivač za MenuTools u AmigaOS 3.2) | 1.0 | C.R.A.N.E (TecniMan) | nije navedena | JavaScript izvor u arhivi | [Aminet readme](https://aminet.net/util/wb/WBMenuEditorV1.0.readme) |
| **UserMenus** | 1.01 (19. februar 2023) | Nathan Hesterman | nije navedena | bez izvora | [Aminet](https://pup.aminet.net/package/util/wb/UserMenus) |
| **NewIcons** | 4.6 (23. jun 1999) | Nicola Salmoria (prvi), Eric Sauvageau, Phil Vedovatti | "potpuno besplatno", bez formalne licence | samo izvor DefIcons podešavanja i ShowNI | [Aminet util/wb/NewIcons46](https://aminet.net/package/util/wb/NewIcons46) |
| **VisualPrefs** | 1.5k (20. oktobar 2001) | Massimo Tantignone | **shareware** | bez izvora | [Aminet readme](https://generic.aminet.net/util/wb/VisualPrefs.readme) |

**"Shadow" i "Custom" meniji:** na Aminet-u i GitHub-u nije nađen Amiga alat po imenu *ShadowMenu*, a `CUSTOMMENU` na Aminet-u je dodatak za CNet BBS, ne meni za radni sto. Zato ova strana to čita kao *funkcije*: senke ispod menija (MagicMenu, popupmenu.library) i sopstveni meniji korisnika (ToolsMenu, MyMenu, MenuTools, UserMenus). Vlasnik je to potvrdio istog dana (odeljak 5).

## 2. Funkcije, tabela po izvoru

**Uklapanje u Neo:** *da* = ide u 1.0 uz korake 613/614/696/699; *kasnije* = 1.1 ili uz Efekte; *ne* = ne treba ili se ne uklapa. Svaki red ima srpski aspekt (pravilo projekta).

### 2a. MagicMenu 2.x i 3.x (GPL-2.0-or-later, smemo da preuzmemo)

| ID | Funkcija | Šta radi | Neo | Srpski aspekt |
| --- | --- | --- | --- | --- |
| MM1 | **Lepljivi meniji** | Meni se otvara desnim tasterom i ostaje otvoren kad pustiš; ponovni pritisak ga zatvara | da | Podešavanje glasi *"Meni ostaje otvoren"*, dobro za starije koji ne mogu da drže taster |
| MM2 | **Pametan izbor** | Meni ostaje otvoren, stavke se biraju levim tasterom | da | Podrazumevano u dečjem profilu i uz ACCESS (koraci 150-154) |
| MM3 | **Spušteni ili iskačući meni po mestu pokazivača** | Na gornjoj traci dobiješ spušteni meni; bilo gde drugde isti meniji iskaču pod pokazivačem | da | Primer menija u demou: *Datoteka, Uredi, Prikaz* na oba pisma |
| MM4 | **Upravljanje tastaturom** | Prečica (Amiga: desni Amiga + Space ili desni Amiga + desni Alt) otvara menije; strelice, Enter, Esc | da | Win + Space je paleta komandi, pa bi taster za meni bio **Win + desni Alt** (kao desni Amiga + desni Alt); radi sa srpskim rasporedom, slova Č Ć Š Ž Đ kao prečice |
| MM5 | **Tri izgleda: ravan, stari 3D, višebojni 3D** (MagicWB) | Crtanje menija prati stil, sa svojom kvačicom i slikom Amiga tastera | da | Svaki Neo izgled donosi svoj stil menija; Korenje i Osternostalgie dobijaju svoju kvačicu |
| MM6 | **Senke, podesive** (3.x: 1-10 px, 1-100 %) | Senka ispod menija; na truecolor ekranu tamni stvarne piksele | da | Senka prati profil Efekata: *Isključeno / Mirno / Puno* |
| MM7 | **Providnost i slika u pozadini** | Pozadina menija se providi, ili prikazuje sliku (i providnu) | kasnije | Slika u pozadini može biti šara *ćilima* (pirotski ćilim) u narodnom izgledu |
| MM8 | **Kašnjenje otvaranja** (3.x: 0-1000 ms) | Podmeniji se otvaraju tek kad miš stane, pa veliki meniji ne trepere | da | Klizač *"Sačekaj pre otvaranja"* |
| MM9 | **Stil razdelnika: udubljen ili preko celog** | Kratka udubljena linija ili linija preko celog menija | da | Sitnica; narodni izgled može da koristi liniju kao *vez* |
| MM10 | **Oznaka podmenija** | Strelica na stavkama koje imaju podmeni | da | Strana strelice prati smer teksta, isto i na ćirilici |
| MM11 | **Isticanje nedostupnih stavki** | I sive stavke svetle pod pokazivačem, radi mirnog izgleda | da | Uz ACCESS (koraci 150-154): izgovoreno *"nedostupno"* |
| MM12 | **Taster za zaobilaženje** | Držanje Alt ili Ctrl pri otvaranju daje običan sistemski meni | da | Siguran izlaz kad se tema pokvari; objašnjeno u *Prvoj pomoći* |
| MM13 | **Ctrl menja 3D/ravno dok je otvoren** | Brza promena izgleda u otvorenom meniju | ne | Previše skriveno; Win+L već menja izgled |
| MM14 | **Posebna podešavanja za spušteni i iskačući meni, Prefs koji posivi ono što ne važi, oblačići pomoći** (3.x) | Dve kolone jedna do druge; kad nešto isključiš, njegovi klizači posive | da | U Prefs-u (korak 699): svaki red ima SR/EN oblačić |
| MM15 | **Meniji koji ne blokiraju** | Ekran se osvežava dok je meni otvoren; nema zamrzavanja | da (pravilo) | Neo kompozitor to već radi; zapisati kao pravilo |
| MM16 | **Provera i popravka zakrpa** | Čuva MagicMenu zakrpe OS-a od drugih zakrpa | ne | Neo meniji su nativni, nema šta da se krpi |
| MM17 | **Sopstvena slika banera u Prefs-u** (`magicmenuprefs.pic`) | Slika korisnika na vrhu uređivača | kasnije | Dijana na baneru po podrazumevanom |

### 2b. popupmenu.library (BSD-2-Clause, smemo da preuzmemo)

| ID | Funkcija | Šta radi | Neo | Srpski aspekt |
| --- | --- | --- | --- | --- |
| PM1 | **Biblioteka menija za svaki program** | Jedna deljena biblioteka crta iskačuće i spuštene menije za sve programe, iz jednog fajla podešavanja | da | Kao deo `neo-ui.library` u `LIBS:`, sa Amiga imenom `popupmenu.library` kao aliasom |
| PM2 | **Ikone i slike u stavkama** | Mala ikona pored teksta, i izabrano/neizabrano stanje | da | Ikone iz Neo seta; srpska zastavica pored stavke jezika |
| PM3 | **Višestruki izbor** | Štikliraš više stavki a meni se ne zatvara | da | Dobro za opcije u *Prikazu* (skriveni fajlovi, veličine) |
| PM4 | **Grupe koje se isključuju** | Izbor jedne stavke briše ostale u grupi | da | Izbor pisma *ćirilica / latinica* kao par |
| PM5 | **Podmeniji koji se pune pri otvaranju** (`PM_SubConstruct`, `PM_AbortHook`) | Podmeni se puni tek kad se otvori: skorašnji fajlovi, Wi-Fi mreže, diskovi | da | *Skorašnji dokumenti*, *Wi-Fi mreže* i *Diskovi* sa srpskim imenima |
| PM6 | **Dodavanje i uklanjanje stavki u radu** | Programi dodaju i sklanjaju svoje stavke | da | Korak 613 to već traži (Otvori, Info, Crunch, *Prevedi*) |
| PM7 | **Meniji u naslovnoj traci prozora** ("windowbar") | Spušteni meni ispada iz samog prozora, ne iz trake ekrana | kasnije | Za one koji isključe gornju traku (`SETENV menubar off`) |
| PM8 | **Oblačić / kutija sa savetom** (`PM_HintBox`) | Kratak savet kad pokazivač stane, nestaje kad se pomeri | da | Dijanini saveti mogu da koriste istu kutiju |
| PM9 | **Kuka za jezik** (`PM_LocaleHook`, `PM_StringID`) | Tekst menija iz kataloga po ID-u | da | SR latinica, SR ćirilica i EN iz jednog ID-a; vezano za Language SDK (1.1) |
| PM10 | **Podebljan, kurziv, senka, obris teksta; stavke sa kutijom boje** | Stilizovan tekst stavke i uzorci boja | da | Kutija boje za birač boja (K lista, koraci 617-619) |
| PM11 | **Animacije otvaranja/zatvaranja** (Fade, Pixels, Rez/Derez) | Meniji se rastapaju pri pojavljivanju i nestajanju | kasnije | Samo uz Efekte *Puno*; *Rez* efekat pristaje retro izgledima |
| PM12 | **Obaveštenja koja se slažu sa animacijom** (10.11) | Iskačuća obaveštenja koja kliznu kad jedno nestane | ne | Neo već ima Lampicu na Traci |
| PM13 | **Jačina senke, dubina, isključivanje "prave" senke** | Snaga senke i granice | da | Isto kao MM6 |

### 2c. Sopstvene stavke korisnika: ToolsMenu, MyMenu, MenuTools + WBMenuEditor, UserMenus (licence nisu navedene: samo inspiracija)

| ID | Funkcija | Šta radi | Neo | Srpski aspekt |
| --- | --- | --- | --- | --- |
| UM1 | **Stavke korisnika u meniju Alati** | Korisnik dodaje programe, skripte i dokumente u meni *Alati* gore | da | Ime menija **Alati / Tools**; prve primer stavke *Kalkulator*, *Pero*, jedna Neo DOS skripta |
| UM2 | **Izabrane ikone idu kao argumenti** | Izabereš fajlove u Kabinetu, pa stavku iz Alata: program dobija te fajlove | da | Primer: *"Pošalji na štampač"* za izabrane PDF-ove |
| UM3 | **Dokumenti se otvaraju svojim programom** | Dokument u meniju se otvara podrazumevanim programom | da | Radi kroz datatypes; primer je fajl sa srpskim receptom |
| UM4 | **Sopstveni meniji i podmeniji** (MenuTools u AmigaOS 3.2) | Ne samo Alati: korisnik pravi novi meni gore, sa podmenijima | da | Npr. meniji *Škola*, *Posao*, *Muzika* koje porodica napravi |
| UM5 | **Tekstualni fajl + vizuelni uređivač, rezerva pre snimanja** | `ENVARC:menus` kao običan tekst, uređivač u Prefs-u, `.bak` pre svakog snimanja | da | Uređivač ceo na srpskom; fajl može da ima ćirilična imena |
| UM6 | **Prozor sa spiskom na prečicu, sortiranje i premeštanje** (ToolsMenu: Ctrl+Alt+T) | Mali prozor sa svim stavkama; prevlačenjem menjaš redosled, sortiraš A-Z | da | Sortiranje po srpskoj azbuci/abecedi (Č posle C, Dž, Lj, Nj kao slova) |
| UM7 | **Razdelnik po imenu** (`-`, `_` ili `~`) | Stavka koja se zove samo `-` postaje linija | da | Isto na oba pisma, bez prevoda |
| UM8 | **Pokreće i komande i programe sa stola** | Stavka može biti Neo DOS komanda ili program sa radnog stola | da | Neo DOS komande na oba jezika (korak 815) |
| UM9 | **Mala plutajuća traka menija** (UserMenus) | Meniji korisnika u malom prozoru na traci, mogu da se pomeraju | kasnije | *Pločica* sa sopstvenim menijem korisnika |

### 2d. NewIcons (besplatno, bez formalne licence: samo inspiracija)

| ID | Funkcija | Šta radi | Neo | Srpski aspekt |
| --- | --- | --- | --- | --- |
| NI1 | **Višebojne ikone bez obzira na paletu** | Ikone imaju prave boje na svakom ekranu | ne | Neo je već truecolor |
| NI2 | **Podrazumevane ikone po tipu fajla** (DefIcons, po sadržaju) | Fajl bez svoje ikone dobija ikonu svog tipa | da | Tipovi sa srpskim imenima (*Slika, Pesma, Dokument*) |
| NI3 | **Ikone bez okvira** | Ikone bez rama | da | Podešavanje izgleda; Korenje bez okvira |
| NI4 | **Providno prevlačenje** | Ikone su providne dok se vuku | kasnije | Uz Efekte *Mirno* i jače |
| NI5 | **Podaci ikona u brzoj memoriji, uključi/isključi kao commodity** | Brzina i prekidač | ne | Ne treba na današnjim PC-jevima |
| NI6 | **Čitanje starih NewIcons i `.info` ikona** | Prikaz ikona Amiga korisnika kakve su bile | kasnije | Uz stavku `.info` ikona na kraju 1.0; zasluga u *Inspired by*. MIT biblioteka [iffliction](https://github.com/damir-sijakovic/iffliction) čita ove formate i smemo da je preuzmemo |

### 2e. VisualPrefs (shareware: samo inspiracija)

| ID | Funkcija | Šta radi | Neo | Srpski aspekt |
| --- | --- | --- | --- | --- |
| VP1 | **Boje ivica aktivnog i neaktivnog prozora** | Druge boje za prednji prozor i ostale | da | Deo svakog izgleda; boje Iskre i Osternostalgie |
| VP2 | **Debljina okvira, visina naslovne trake nevezana za font** | Deblji ili tanji okviri i naslovne trake | da | Veća naslovna traka uz ACCESS veliki tekst |
| VP3 | **Položaj naslova: na sredini trake za vučenje ili cele trake** | Gde stoji naslov prozora | da | Malo podešavanje u Prefs › Izgled |
| VP4 | **Dugmad za kruženje kao iskačući meniji** | Dugme za kruženje otvara spisak umesto da korača | da | Direktno ide uz menije: biranje jezika i pisma postaje iskačuće |
| VP5 | **Isti stil dugmadi u svim alatima** (MUI, ClassAct, DirOpus, Scalos) | Jedan izgled u svakom programu | kasnije | Poklapa se sa korakom 750 (Linux programi u Neo izgledu, 1.2) |
| VP6 | **Izgled po ekranu ili jedan za sve** | Svaki ekran svoj stil | kasnije | Uz planove za više monitora; jedan monitor na ćirilici, drugi na latinici? |

## 3. Šta smemo da preuzmemo, a šta samo inspiriše

NBPOS je GPLv3-or-later i pisan u Rust-u, pa "preuzeti" znači preneti logiku, zadržati redove o autorskim pravima i navesti izvor; originalni C kod se ne ubacuje.

| Izvor | Licenca | Sa GPLv3 | Šta to znači za Neo |
| --- | --- | --- | --- |
| MagicMenu 2.x i 3.x | GPL-2.0-or-later | **slaže se** ("or later" dozvoljava upotrebu pod GPLv3) | Smemo da prenesemo ponašanje, raspored podešavanja, računanje senke i providnosti; autori ostaju u zaglavlju fajla i u *Inspired by* |
| popupmenu.library | BSD-2-Clause | **slaže se** | Smemo da prenesemo ideje API-ja, imena oznaka, kod senke i animacije; BSD napomena ostaje |
| ToolsMenu, MyMenu, WBMenuEditor | nije navedena | **nejasno** | Samo inspiracija dok autor ne potvrdi licencu; ToolsMenu i MyMenu imaju izvor, pa možemo da pitamo |
| UserMenus | nije navedena, bez izvora | ne | Samo inspiracija |
| AmigaOS 3.2 MenuTools | zatvoreno (Hyperion) | ne | Samo inspiracija |
| NewIcons | "besplatno", bez licence | ne | Samo inspiracija; format ikona čitati iz javne dokumentacije ili MIT biblioteke iffliction |
| VisualPrefs | shareware | ne | Samo inspiracija |

## 4. Prvih pet za Neo

| # | Funkcija | Zašto prvo | Gradi na |
| --- | --- | --- | --- |
| 1 | **UM1 + UM4 + UM5: sopstveni meniji korisnika (Alati / Tools)** | Tačno vlasnikova želja; mali posao na traci menija | 614, 699 |
| 2 | **MM1 + MM2: lepljivi meniji i pametan izbor** | Lakše za starije, decu i touchpad | 613, 614 |
| 3 | **MM3: spušteni ili iskačući meni po mestu pokazivača** | Spaja 613 i 614 u jedan osećaj | 613, 614 |
| 4 | **MM4: puno upravljanje menijima sa tastature** | Pristupačnost i brzina; taster Menu i Shift+F10 već postoje | 613, 150-154 |
| 5 | **PM5 + PM6: meniji koji se sami pune i programi koji dodaju stavke** | Skorašnji fajlovi, Wi-Fi, diskovi, i "programi dodaju svoje stavke" iz koraka 613 | 613, 625 |

Blizu vrha: MM6 podesive senke, PM2 ikone u menijima, VP4 dugmad za kruženje kao iskačući meniji.

## 5. Koraci 950 do 959

Vlasnikov odgovor (23. decembar 2026): "shadow" i "custom" su značili **menije sa senkom i menije po meri kao funkcije**, ne programe. Napraviti korake za pet predloga iznad, plus senke i opcije prilagođavanja, i dodati njegove nove ideje: **Traka i traka menija se sakriju posle nekog vremena bez upotrebe i vrate kad ih miš dotakne**, **desni klik u gornjem delu ekrana otvara menije**, **providne trake kao zamena za sakrivanje** i **režim fokusa u programima, kad trake nestanu**.

**Koja verzija:** po pravilu iz [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md) (PR #279), funkcija ide u 1.2 dok je 1.2 ispod oko 250 č-m; veći posao ide u 1.3. 1.2 je danas oko 175 do 245 č-m, pa u 1.2 idu samo najmanji koraci koje vlasnik najviše želi i 1.2 ostaje ispod granice. Ostalih sedam (8 č-m) ide u 1.3. Vlasnik je istog dana prihvatio korake i prebacio **952 u 1.0** (*„Da prihvatam ali 952 ide u 1.0”*): 950 i 951 ostaju u 1.2 (3,25 č-m, 1.2 oko 178,25 do 248,25 č-m). Koraci 613 (meni na desni klik) i 614 (traka menija) ostaju u 1.0 kakvi jesu; ovi koraci grade na njima.

Svaki korak prati pravila projekta: stavka u meniju i u Prefs-u, Neo DOS i Neo BASIC pored GUI-ja, docs SR + EN, *Inspired by* i demo/video na milestone-u. Tasteri su predlozi, proveravaju se prema tabeli Win tastera pri kodiranju.

| Korak | Verzija | Šta | Inspired by (izvor, platforma, godina) | Oko | Srpski aspekt |
| --- | --- | --- | --- | --- | --- |
| **950** | **1.2** | **Tvoji sopstveni meniji**: meni **Alati** (EN *Tools*) na traci menija u koji dodaješ programe, skripte, dokumente i Neo DOS komande; sopstveni meniji gore sa podmenijima (npr. *Škola*, *Posao*, *Muzika*); fajlovi izabrani u Kabinetu idu kao argumenti; stavka koja se zove `-` je linija razdelnika. Čuva se kao običan tekst u `ENVARC:menus` (ćirilica dozvoljena), uređuje u Prefs › Meniji sa prevlačenjem i sortiranjem A-Š, `.bak` pre svakog snimanja; **Win+Alt+T** otvara mali spisak svih stavki; Neo DOS `MENU ADD/REMOVE/LIST`, Neo BASIC `MENU ADD` (UM1-UM8) | ToolsMenu (Kim Fastrup Larsen, AmigaOS, 1990-te do 2024), MyMenu (Ralf Stecher, AmigaOS, 1998), MenuTools (AmigaOS 3.2, 2021) | 2,5 č-m | Sortiranje po srpskom redu (Č posle C; Dž, Lj, Nj kao slova); prve primer stavke *Kalkulator*, *Pero*, jedna Neo DOS skripta |
| **951** | **1.2** | **Meniji koji ostaju otvoreni**: *lepljivi* (otvara se desnim tasterom, ostaje kad pustiš, drugi pritisak zatvara) i *pametan izbor* (ostaje otvoren, biraš levim tasterom); posebno za spuštene i iskačuće menije; pametan izbor je podrazumevan u dečjem profilu i uz ACCESS (MM1, MM2) | MagicMenu (Martin Korndörfer, AmigaOS, 1993), lepljivi režim popupmenu.library (Henrik Isaksson, 1997) | 0,75 č-m | Podešavanje glasi *"Meni ostaje otvoren"*; pomaže starijima koji ne mogu da drže taster |
| **952** | **1.0** (owner, 23 Dec) | **Spušteni ili iskačući po mestu pokazivača, i desni klik gore**: na traci menija meniji se spuštaju; bilo gde drugde isti meniji prednjeg programa iskaču pod pokazivačem (podešavanje, isključeno po podrazumevanom, jer običan desni klik na stolu zadržava meni iz koraka 613); **desni klik u gornjem delu ekrana** (gornji pojas; kasnije i kad je traka menija sakrivena korakom 957) otvara menije trake menija, kao na Amigi (MM3 + vlasnikova ideja) | MagicMenu "zavisno od položaja pokazivača" (AmigaOS, 1993); desni taster miša i meniji naslovne trake ekrana na Amigi (Commodore, 1985) | 0,75 č-m | Demo pokazuje *Datoteka, Uredi, Prikaz* na oba pisma |
| **953** | **1.3** | **Meniji sa tastature**: **Win+desni Alt** otvara traku menija (kao desni Amiga + desni Alt), strelice se kreću, Enter otvara ili bira, Esc vraća nazad; podvučeno slovo bira, i Č Ć Š Ž Đ; držanje Alt ili Ctrl pri otvaranju daje običan sistemski meni, siguran izlaz kad se izgled pokvari (MM4, MM12) | Upravljanje tastaturom u MagicMenu (AmigaOS, 1993); Alt meniji u Windows-u (1985) | 0,75 č-m | Radi sa srpskim rasporedima (latinica i ćirilica) |
| **954** | **1.3** | **Bogatije stavke menija**: podmeniji koji se pune pri otvaranju (skorašnji dokumenti, Wi-Fi mreže, diskovi), programi dodaju i sklanjaju svoje stavke dok rade, male ikone pored stavki, više kvačica bez zatvaranja menija, grupe u kojima jedan izbor briše ostale (ćirilica / latinica), kutije sa savetom; tekst iz kataloga po ID-u; deo `neo-ui.library` u `LIBS:` sa `popupmenu.library` kao Amiga aliasom (PM1-PM6, PM8, PM9) | popupmenu.library (Henrik Isaksson, AmigaOS, 1996-2002; BSD-2, amigazen 2026) | 1,5 č-m | *Skorašnji dokumenti*, *Wi-Fi mreže*, *Diskovi*; jedan ID daje SR latinicu, SR ćirilicu i EN |
| **955** | **1.3** | **Meniji sa senkom**: senka ispod svakog menija i iskačućeg prozorčića, udaljenost 1 do 10 px i jačina 1 do 100 %, tamni stvarne piksele; prati profil Efekata (*Isključeno*: bez, *Mirno*: blaga, *Puno*: duboka) i GPU klasu (MM6, PM13) | Podesive senke u MagicMenu 3 (AmiKit, AmigaOS, 2026), senke u popupmenu.library (1997) | 1 č-m | Imena profila *Isključeno / Mirno / Puno* |
| **956** | **1.3** | **Meniji po meri, izgled**: svaki izgled donosi svoj stil menija (ravan, 3D, višebojni 3D) sa svojom kvačicom; razdelnici kratki ili preko cele širine; kašnjenje otvaranja 0 do 1000 ms; strelica podmenija; isticanje sivih stavki; providna pozadina ili slika; animacija otvaranja/zatvaranja (rastapanje, *rez*) samo uz Efekte *Puno*; u Prefs › Meniji dve kolone (spušteni, iskačući) koje posive ono što ne važi, sa SR/EN oblačićem u svakom redu (MM5, MM7-MM11, MM14, PM10, PM11) | MagicMenu 2.x i 3.x (AmigaOS, 1993-2026), MagicWB (Martin Huttenloher, 1993), popupmenu.library (1996-2002) | 1,5 č-m | Pozadina *ćilim* (pirotski ćilim) i razdelnik kao vez u narodnom izgledu |
| **957** | **1.3** | **Trake koje se same sakriju**: posle vremena bez upotrebe (Prefs: 2, 5, 10 s ili nikad) Traka i traka menija kliznu van ekrana; dodir ivice ekrana mišem, pritisak na Win ili obaveštenje Lampice ih vraća; isključeno po podrazumevanom, u dečjem profilu nikad uključeno osim ako ga odrasli uključi | Automatsko sakrivanje trake zadataka u Windows 95 (1995), automatsko sakrivanje trake menija u OS X El Capitan (2015), Amiga backdrop prozori preko naslovne trake (1985) | 1,5 č-m | Podešavanje glasi *"Sakrij trake kad miruju"* |
| **958** | **1.3** | **Providne trake umesto sakrivanja**: treći izbor pored *Uvek vidljive* i *Sakrij*: posle istog čekanja trake izblede do zadate providnosti (20 do 80 %) i postanu pune kad se miš približi; uz Efekte *Isključeno* prelazi na obično sakrivanje | Aero staklo u Windows Vista (2007), prilagodljiva providnost panela u KDE Plasma (2014), providni meniji u MagicMenu (1997) | 0,75 č-m | Tri izbora *Uvek vidljive / Sakrij / Providne* |
| **959** | **1.3** | **Režim fokusa u programima**: Prikaz › Fokus (**Win+Shift+F**) sakriva Traku, traku menija i trake alata samog programa, pa ostaje samo posao; miš na gornjoj ivici ili Win ih pokaže na tren, Win+Shift+F ili dva puta Esc završava; prvo Quill, Pero, NeoPhoto, NeoFilm i Putnik; Neo DOS `FOCUS ON/OFF`, Neo BASIC `FOCUS` | WriteRoom (Hog Bay Software, macOS, 2007), ceo ekran u Mac OS X Lion (2011), Zen režim u VS Code (2016) | 1 č-m | Ime *Fokus* / *Focus mode*; mala Dijana u uglu prvi put kaže *"Samo ti i tekst"* |

| Verzija | Koraci | Oko |
| --- | --- | --- |
| 1.0 | 952 (vlasnik ga je prebacio, 23. decembar 2026) | 0,75 č-m (1.0 oko 5 564,25 č-m) |
| 1.2 | 950, 951 | 3,25 č-m (1.2 oko 178,25 do 248,25 č-m, ispod granice od 250) |
| 1.3 | 953 do 959 | 8 č-m |
| **Ukupno** | **950 do 959** | **12 č-m** |

Sledeći slobodan korak posle ovih bio je 972, 23. decembra 2026; od tada su zauzeti brojevi do 1441. Tekući sledeći slobodan korak je uvek poslednja linija *Sledeći slobodan korak* u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md): **1442** 30. decembra 2026.

## Inspired by

| Izvor | Platforma | Godina |
| --- | --- | --- |
| MagicMenu (Martin Korndörfer; kasnije Olaf Barthel, Stephan Rupprecht, Jens Langner; 3.x Jan Zahurancik, AmiKit) | AmigaOS | 1993; GPL 2009; 3.0/3.1 2026 |
| popupmenu.library (Henrik Isaksson; amigazen project) | AmigaOS, AROS | 1996-2002; 10.11 2026 |
| ToolsMenu (Kim Fastrup Larsen) | AmigaOS | 1.11.4, 2024 |
| MyMenu (Ralf Stecher) | AmigaOS | 1998 |
| MenuTools (AmigaOS 3.2) i WBMenuEditor (C.R.A.N.E) | AmigaOS 3.2 | 2021+ |
| UserMenus (Nathan Hesterman) | AmigaOS, AROS | 2023 |
| NewIcons (Nicola Salmoria, Eric Sauvageau, Phil Vedovatti) | AmigaOS | 1995-1999 |
| VisualPrefs (Massimo Tantignone) | AmigaOS | 1998-2001 |
| MagicWB izgled (Martin Huttenloher) | AmigaOS | 1993 |
