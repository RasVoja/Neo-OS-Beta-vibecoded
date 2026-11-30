# Šta samo NBPOS radi

[English](UNIQUE-FEATURES.md) · **Srpski** · Ažurirano 28. novembra 2026.

Posebna lista stvari koje Neo Boing Platinum OS (NBPOS) radi drugačije od svih današnjih sistema koje znamo: Windows, macOS, Linux radne površine (GNOME, KDE), ChromeOS, Haiku i današnji sistemi nalik Amigi. Uz svaku stavku pošteno piše šta joj je najbliže, da se tvrdnja može proveriti. „Koliko znamo” važi za svaki red: ako znaš sistem koji nešto od ovoga već radi, otvori issue i ispravićemo stranicu.

Sve ovde je **[lite]** ili **[gotovo]** i radi na običnim x86_64 i ARM računarima; ništa ne traži Neo hardver. Jedini izuzetak u listi dokazanih ideja je rukopis (Newton), koji tu stoji samo kao ideja za daleku budućnost.

Oznake: **[gotovo]** radi i testirano je u CI-ju · **[lite]** planirano za Lite.

## Sto i ekrani

| # | Funkcija | Šta je drugačije | Najbliže postojeće | Stanje |
| --- | --- | --- | --- | --- |
| 1 | **Vidžeti kao ekran iza** (Pro režim) | Vidžeti žive na svom sloju između stola i programa. Povučeš program malo nadole i vidžeti su tu; sloj ostaje gde ga pustiš | macOS Dashboard (poseban Space, ukinut 2019), Windows tabla vidžeta koja uklizi sa strane | [lite] |
| 2 | **Amiga povlačenje ekrana na današnjim PC-jevima** | Povučeš program preko celog ekrana nadole za naslovnu traku i vidiš šta je iza; ostaje gde ga ostaviš ([AMIGA.sr.md](AMIGA.sr.md), A10) | AmigaOS i MorphOS na svom hardveru; nijedan uobičajeni PC sistem | [lite] |
| 3 | **Prozori pamte monitor po njegovom identitetu** | Svaki prozor zna monitor po proizvođaču, modelu i serijskom broju, i vraća se na njega kad se monitor ponovo utakne ([MULTI-MONITOR.sr.md](MULTI-MONITOR.sr.md)) | Windows 11 i macOS ponekad pri ponovnom povezivanju, ne po programu | [lite] |
| 4 | **Profili monitora jednim klikom** | „Rad”, „Bioskop”, „Prezentacija”: monitori, rezolucije, Traka i koji program ide na koji monitor, sve jednim klikom | DisplayFusion i slični plaćeni dodatni programi; ništa ugrađeno | [lite] |
| 5 | **Video zid bez posebnog programa** | Mnogo monitora ili projektora kao jedna slika, sa ispravkom okvira, raspoređeno prevlačenjem; kasnije i preko više NBPOS računara | NVIDIA Mosaic i AMD Eyefinity (samo neke kartice), posebni programi za video zidove | [lite] |
| 6 | **Prikaži jedan prozor na drugom monitoru** | Živa kopija samo jednog prozora ide na projektor ili televizor; ostatak tvog stola ostaje privatan | prikaz za predavača unutar pojedinih programa, deljenje prozora u programima za pozive | [lite] |
| 15 | **Pametno spuštanje** (Smart Drop) | Dok vučeš, sistem zna tip objekta (preko Datatypes), a odredište **pre nego što pustiš** pokaže šta će uraditi sa njim („Album: dodaj 3 slike”, „Pismo: priloži”, „DreamCatcher: beleška sa vezom”). Pretvara u letu kad odredištu treba drugi tip (TIFF spušten na veb formular postaje JPEG, URL spušten na DreamCatcher postaje beleška sa vezom). **Polica** na ivici ekrana čuva fajlove između programa. Modifikatori su svuda isti: bez = premesti, Ctrl = kopiraj, Alt = veza (alias), Shift = pitaj. Ikone programa na Traci su odredišta za spuštanje, kao na Amigi i klasičnom Mac-u | macOS vučenje sa Option i Command, police drugih proizvođača (Yoink, Dropover), KDE meni „Premesti / Kopiraj / Poveži” pri spuštanju; nijedno ne pokazuje unapred šta će odredište uraditi niti pretvara usput | [lite] |

## Jezik i dokumenti

| # | Funkcija | Šta je drugačije | Najbliže postojeće | Stanje |
| --- | --- | --- | --- | --- |
| 7 | **Otvoreni prevod desnim klikom, bez interneta** | Bilo koji dokument, stranica ili izbor na neki veliki svetski jezik, lokalnim otvorenim alatom (LibreTranslate sa Argos modelima); ništa ne ide u oblak | Firefox lokalni prevod (samo veb stranice), macOS Translate (izbori, Apple modeli) | [lite] |
| 8 | **Jezik se menja dok radiš** | Ceo sistem menja jezik bez ponovnog pokretanja i bez zatvaranja dokumenata; latinica i ćirilica se menjaju odvojeno od jezika | GNOME, KDE i Windows traže odjavu ili ponovno pokretanje | [lite] |
| 17 | **Jedan dokument u tri režima, pravo u mejl** | Pero menja jedan dokument između običnog teksta, Markdown WYSIWYG-a (podrazumevano) i HTML WYSIWYG-a sa prikazom izvora; isti dokument se izvozi u HTML, PDF i EPUB i odlazi kao HTML mejl sa slikama u tekstu jednom komandom ili jednim prevlačenjem na Pismo. Poslat drugom Neo korisniku stiže kao živi fajl koji oboje menjaju ([WRITE-SEND-TALK.sr.md](WRITE-SEND-TALK.sr.md)). Inspirisano sa: Dreamweaver (Macromedia, 1997), MetalWeb (Amiga, kraj devedesetih), RocketCake (Ambiera, 2010-te), Typora (2015), YAM (Amiga, 1995) | Typora i Obsidian (samo Markdown), Word-ovo Pošalji kao mejl (DOCX, samo Windows), Google Docs (oblak i nalog) | [lite] |
| 19 | **Svaka adresa je mesto** | Adresa, ime mesta ili koordinate u bilo kom programu (Pero, Pismo, Razgovor, Vidik, Rokovnik, čak i Neo DOS) prepoznaju se na tvom računaru kao tip podataka; klik ih otvara u Mapi, bez interneta, a desni klik daje *Ruta odavde*. Pošalji lokaciju u Razgovoru, mesta u Rokovniku i DreamCatcher-u, i zborna mesta škole preko Školske klupe ([MAP.sr.md](MAP.sr.md)). Inspirisano sa: Amiga tipovi podataka (AmigaOS 3.0, 1992), Apple data detectors (Mac OS X 10.5, 2007), Organic Maps (2021) | macOS data detectors otvaraju Apple Maps (uz internet, Apple programi); Android veze vode u Google Maps (uz internet, nalog) | [lite] |

## Karakter i ponašanje

| # | Funkcija | Šta je drugačije | Najbliže postojeće | Stanje |
| --- | --- | --- | --- | --- |
| 9 | **Dijana, stanarka koja nikad ne prekida** | Logo je lik koji živi na Traci, pozdravlja, spava, da savet posle greške i kaže laku noć, ali nikad ne iskače na put ([MASCOT.sr.md](MASCOT.sr.md)) | Clippy (on je prekidao), ljubimci za radnu površinu (nisu deo sistema) | [gotovo] prvi deo |
| 10 | **Tri navike za reset odjednom** | Rade Ctrl+Alt+Del (DOS i Windows), Ctrl+Neo+Esc (Amiga) i oba Shift tastera + Esc za tvrdi reset (RISC OS) | svaki sistem ima samo svoju | [gotovo] |
| 16 | **Smisao za humor koji se može isključiti** | Platinasta loptica, namigivanja Planu 9 i Autostoperskom vodiču, rečenice dana iz naučne fantastike i epske fantastike, haiku od sistema, ime za tvoj računar, tvoj lični moto i Šašavi mod; jedan prekidač ih sve gasi, a prava poruka je uvek prva ([EASTER-EGGS.sr.md](EASTER-EGGS.sr.md)). Inspirisano sistemom **Plan 9 from Bell Labs** (i filmom *Plan 9 from Outer Space*), namerno | `fortune` na Unixu, skrivene igre u starim sistemima | [gotovo] prvi deo (`PLAN9`, `ULLA`, `BOING`, `KNIGHT`, `KOAN`, `HAIKU` u Neo DOS-u) |
| 11 | **Svaki program kaže na čemu je zasnovan** | Jednostavna imena (Album, FilmCraft, PhotoCraft) i, na uvodnom ekranu, u O programu i u Pomoći, otvoreni projekat ispod (gThumb, Kdenlive, GIMP) ([APP-NAMES.sr.md](APP-NAMES.sr.md)) | Linux distribucije pokazuju samo originalna imena | [lite] |

## Ugrađeni servisi

| # | Funkcija | Šta je drugačije | Najbliže postojeće | Stanje |
| --- | --- | --- | --- | --- |
| 12 | **Mreža kao tip podataka** | Prikaz veba, udaljeni folderi (FTP, SFTP, SMB, WebDAV), Flash (Ruffle), Java (`.jar`) i prevod su sistemske usluge koje koristi svaki program, kao što su Amiga tipovi podataka činili format poznatim svakom programu ([NETWORK-DATA.sr.md](NETWORK-DATA.sr.md)) | macOS WebKit i GVfs/KIO na Linuxu pokrivaju po deo; niko ih ne tretira kao jednu porodicu sa jednim spiskom privatnosti | [lite] |
| 13 | **Udaljeni server je ikona diska sa imenom** | `NAS:` ili `POSAO:` na stolu, isto u Ormaru, Neo DOS-u i svakom programu, montiran namerno i naveden kao običan tekst | AmigaOS spisak za montiranje; Linux i macOS montiraju mrežne foldere ali ih kriju u bočnoj traci | [lite] |
| 14 | **Samo drajveri koji tvom hardveru trebaju** | Drajver se pokreće tek kad se nađe njegov uređaj, a uređaj utaknut kasnije tada pokrene svoj drajver; spisak onoga što radi je vidljiv ([NETWORK-DATA.sr.md](NETWORK-DATA.sr.md)) | AmigaOS `DEVS:` i unosi za montiranje; Linux učitava module na zahtev, ali podrazumevana slika nosi hiljade | [gotovo] delimično |
| 20 | **Instaler koji pokaže plan i može da vrati** | Pre nego što išta upiše, instaler navede svaki korak običnom rečenicom (*Smanji „Podaci” sa 900 GB na 700 GB. Napravi „Neo” od 200 GB.*), nikad ne dira sistemsku Windows ni EFI particiju, i čuva zapis za vraćanje koji kasnije, sa živog štapića, uklanja samo ono što je dodao ([INSTALLER.sr.md](INSTALLER.sr.md)). Inspirisano sa: Enhancer PartitionWizard (AmigaOS 4), HDToolBox (AmigaOS, 1990), Boot Camp Assistant (2006) | Ubuntu i Fedora instaleri pokažu sažetak, ali bez vraćanja; Windows Setup i macOS nemaju plan rečima | [lite] |
| 21 | **Pokretanje sistema koje možeš da pročitaš, izmeniš i vratiš** | Pokretanje ostaje jedna čitljiva skripta, `S:Startup-Sequence`; Uređivač pokretanja prikazuje svaki red sa sekundama koje košta i prekidačem, a držanje Esc (ili oba dugmeta miša) na uvodnoj slici otvara meni sa *Bezbednim pokretanjem* i *Pokreni kao poslednji put kad je radilo* ([ADVANCED.sr.md](ADVANCED.sr.md)). Inspirisano sa: AmigaOS `Startup-Sequence` (1985) i Early Startup Control (Kickstart 2.0, 1990) | Windows ima msconfig i karticu Pokretanje, ali je samo pokretanje skriveno; Linux ima čitljive systemd jedinice i `systemd-analyze`, ali bez uređivača za obične korisnike; macOS ima samo Login Items | [lite] |
| 22 | **Tvoja podešavanja kao verzije** | Sistem je potpisan sloj samo za čitanje, pa su tvoji samo dokumenti i podešavanja. Svaki program čuva podešavanja u svom izolovanom `ENV:` folderu; svako *Sačuvaj* je verzija, čuva se deset, Podešavanja › *Istorija* vraćaju jednu klikom; DeLorean prvo bekapuje `ENVARC:`, Syncthing može da ga nosi na tvoje ostale računare, a ažuriranje ga nikad ne dira ([ADVANCED.sr.md](ADVANCED.sr.md), X17). Inspirisano sa: AmigaOS `ENV:` i `ENVARC:` (AmigaOS 2.0, 1990), NixOS generacije (2006) | NixOS i Silverblue vraćaju ceo sistem, ne podešavanja jednog programa; Windows i macOS čuvaju podešavanja u zajedničkom registru ili folderima bez istorije | [lite] |
| 23 | **Jedan video, tri posla, desnim klikom** | FilmCraft je podrazumevani video program i sam bira pravi format za svaki posao: FFV1 kao original bez gubitka, ProRes ili DNxHR proksiji napravljeni u pozadini za glatko sečenje, AV1 za objavu, na grafičkoj kartici kad može (Intel Arc AV1, AMD VA-API, NVIDIA NVENC); svaki video bilo gde dobija *Konvertuj u…* sa Veb, Mobilni, Arhiva, YouTube i Za montažu ([CREATIVE-APPS.sr.md](CREATIVE-APPS.sr.md)). Inspirisano sa: Cinelerra (Heroine Virtual, Linux, 2002) i Cinelerra-GG (Linux, 2010-te), proksi tok rada DaVinci Resolve-a (Blackmagic Design, 2010-te), MovieShop / VLab Motion (Macro System, Amiga, 1995: nelinearna montaža, A/B roll prelazi, Motion-JPEG, slobodan pristup snimljenom materijalu), preseti HandBrake-a (2003) | DaVinci Resolve (proksiji, zatvoren kod; na Linuxu H.264 i H.265 samo u plaćenom Studiju), Kdenlive (proksiji ručno), HandBrake (poseban program); nijedna radna površina nema konverziju u menadžeru fajlova kao podrazumevanu | [lite] |
| 24 | **Vraćanje koje prvo pokaže prošlost** | DeLorean čuva samo ono što je tvoje (podešavanja sa verzijama, dokumente, Sto) u jedan tar i zstd fajl koji svaki sistem može da otvori. Vraćanje pokaže datum i pregled: sliku Stola iz kopije pored današnje i običan spisak onoga što će se promeniti; dve potvrde, druga imenuje datum; povratna karta poništava jednim klikom; alat za particije u hitnim slučajevima je odvojen ([BACKUP.sr.md](BACKUP.sr.md)). Inspirisano sa: Amiga Backup Version 3 (AmigaOS 3.2, 2020-e), AMI-Back i Diavolo Backup (Amiga, 1990-e), Time Machine (macOS 10.5, 2007) | Time Machine (pregled po datumu, bez pregleda celog rezultata, samo Mac), Windows File History, Déjà Dup; nijedan ne pokazuje Sto tada i sada pre vraćanja | [lite] |
| 25 | **Pomoć koja zna odakle dolaziš** | Jedna pretraga za strane pomoći, stavke menija, Podešavanja i fajlove; reči iz Windows-a, Mac-a, Linuksa i Amige vode do Neo imena; strane *Ako prelazite sa…* sa tabelama tastera i videima za Windows, macOS, Linux, AmigaOS/MorphOS/AROS, QL, Spectrum, Commodore i konzole; ažuriraju se sa OS-om ([HELP.sr.md](HELP.sr.md)). Inspirisano sa: AmigaGuide (1992), Apple Guide (System 7.5, 1994), pretraga u meniju Help (Mac OS X 10.5, 2007) | Pretraga menija Help u macOS-u (samo meniji), pretraga Podešavanja u Windows-u; vodiči za prelazak postoje kao veb strane, ne u sistemu | [lite] |
| 26 | **Svaki program se smanjuje u vidžet, a jedan put zvuka služi svaki čip** | Umanjiš program i on postaje mali živi vidžet na stolu, koji opisuje sam program, pa je muzički plejer kao plejer na početnom ekranu telefona, renderovanje pokazuje napredak, pošta broj nepročitanih; medijski tasteri i glasovne komande bez mreže uvek stižu do plejera koji je poslednji svirao; Sonic Weapon svakom čipu, od Sound Blastera 16 do profesionalnog interfejsa, sam daje najbolji režim ([WIDGETS.sr.md](WIDGETS.sr.md), [MUSIC.sr.md](MUSIC.sr.md) M8). Inspirisano: BeOS Replicants (Be Inc., 1998), Android vidžeti (Google, 2009), Winamp (Nullsoft, 1997), Amiga AHI (Martin Blom, 1996), PipeWire (2017) | Android i iOS vidžeti (telefoni, poseban kod za vidžet), BeOS i Haiku replikanti (malo programa), KDE Plasma medijske kontrole (samo MPRIS); nijedan desktop ne pretvara umanjenje u vidžet | [lite] |
| 18 | **Razgovor: čet i fajlovi bez naloga** | Računari na istoj mreži sami nalaze jedni druge (mDNS), dopisuju se sa slikama u tekstu i šalju fajlove bilo koje veličine prevuci-i-pusti, šifrovano, bez servera, bez naloga i bez broja telefona; dokumenti poslati ovako su živi fajlovi; XMPP ili Matrix samo ako ga uključiš. U školi isti sloj nosi Školsku klupu ([WRITE-SEND-TALK.sr.md](WRITE-SEND-TALK.sr.md)). Inspirisano sa: WookieChat (Amiga, 2000-te), Bonjour (Mac OS X, 2002), LocalSend (2022), Veyon (2017) | LocalSend i AirDrop (samo fajlovi), Briar (telefoni), Element i WhatsApp (nalozi i serveri) | [lite] |

## Dokazane ideje, od 1982. do danas

Nisu nove, i u tome je poenta: svaka je olakšala život na sistemu koji su ljudi voleli, a većina se izgubila kad su ti sistemi nestali. NBPOS ih vraća na običnim računarima. Godina je prvo javno izdanje koje je imalo ideju.

| Godina | Ideja i odakle je | Šta korisnik dobija | U NBPOS-u | Stanje |
| --- | --- | --- | --- | --- |
| 1982 | **Trenutno pokretanje**, ZX Spectrum i Commodore 64 (sistem u ROM-u): spreman za kucanje za oko sekundu | Nema čekanja; računar deluje kao kućni aparat | Cilj: Lite do stola za manje od 5 s sa SSD-a na referentnom računaru; pokreću se samo potrebni drajveri | [lite] |
| 1983 | **Poništi i rad usmeren na dokument**, Apple Lisa | Greška ne košta ništa; otvaraš dokumente, ne programe | Poništi svuda, Blokovi (šabloni), nema dugmeta Sačuvaj ([CLASSIC-MAC.sr.md](CLASSIC-MAC.sr.md)) | [lite] |
| 1985 | **RAM disk koji preživi topli restart**, Amiga `RAM:` i kasnije `RAD:` | Radni fajlovi sačuvani preko restarta | `RAD:` ([RAD.sr.md](RAD.sr.md)) | [lite] |
| 1985 | **Unosi za montiranje i `DEVS:`**, AmigaOS | Svaki uređaj ima ime, pokreće se samo kad se koristi i lako se vidi | `DEVS:`, `MOUNT`, `ASSIGN`, drajver po uređaju ([NETWORK-DATA.sr.md](NETWORK-DATA.sr.md)) | [gotovo] delimično |
| 1985 | **Fajl sistemi kao hendleri**, AmigaOS (FFS 1988) | Nova vrsta diska je jedan mali modul; bez ponovnog prevođenja kernela, bez restarta | Neo hendleri za fajl sisteme: FAT32, exFAT, ext3/4, NTFS, Amiga OFS/FFS, SFS, PFS3 ([FILESYSTEM.sr.md](FILESYSTEM.sr.md)) | [lite] |
| 1987 | **Port za skripte u svakom programu**, ARexx (uz AmigaOS 2.0 od 1990) | Programi rade zajedno: jedna skripta kaže Peru, Ormaru i pošti šta da rade | Lux port u svakom programu, sa komandama u ARexx stilu, iz Neo DOS-a i iz Pera | [lite] |
| 1988 | **Program je folder koji zna kako da se pokrene**, RISC OS `!Run` i `!Boot` | Instaliraš kopiranjem jedne ikone, ukloniš brisanjem; nema instalera ni ostataka | Neo paket programa: jedan folder sa programom, ikonom, tipovima fajlova i skriptom za pokretanje | [lite] |
| 1989 | **Prevuci da sačuvaš**, RISC OS | Čuvaš tako što prevučeš ikonu fajla iz programa pravo u bilo koji folder | Ormar i svaki Neo Kit program ([RISC-OS.sr.md](RISC-OS.sr.md)) | [lite] |
| 1989 | **Meni usluga**, NeXTSTEP | Svaki program nudi svoje radnje (prevedi, pošalji na telefon, napravi PDF) svakom drugom programu | Meni na desni klik koji pune sistemske usluge, prvo Otvoreni prevod | [lite] |
| 1990 | **Biranje igre po velikim slikama**, izbor igara na Neo Geo MVS ormanu (SNK), kasnije početni ekrani 3DO-a i Amige CD32 (1993) | Igre se nalaze po koricama i pokretnoj slici, džojpedom, sa kauča | Arkadna sala: pločice korica, isečci na fokus, police, brza pretraga, režim za kauč ([GAMES.sr.md](GAMES.sr.md)) | [lite], koraci 292–297 |
| 1991 | **Alias koji prati original**, klasični Mac System 7 | Veza radi i kad se fajl premesti ili preimenuje | Neo veza, prati fajl po identitetu, ne po putanji | [lite] |
| 1992 | **Tipovi podataka (datatypes)**, AmigaOS 3.0 | Sistem zna tip fajla po sadržaju, ne po ekstenziji; svaki program otvara svaki poznat format | Tipovi podataka, preko 1.000 formata, dekoderi u pesku; i mreža ([NETWORK-DATA.sr.md](NETWORK-DATA.sr.md)) | [lite] |
| 1992 | **Sve je fajl, i mrežni uređaji**, Plan 9 iz Bell Labs | Jedan način da se dođe do diska, servera ili uređaja | Filozofski osnov Neo sistema montiranja: diskovi, serveri i uređaji otvaraju se kroz ista imena | [lite] |
| 1993 | **Prepoznavanje rukopisa**, Apple Newton | Pišeš po ekranu i to postaje tekst | Daleka budućnost, ovde samo pomenuto; nije planirano za Lite | ideja |
| 1993 | **Maske za tastaturu**, kontroler Atari Jaguar-a (Atari Corp.) | Mali panel tastera uvek pokazuje šta tasteri rade u programu u prvom planu | Maska tastature izgleda Noćna mačka; svaki program može da donese svoju ([THEMES.sr.md](THEMES.sr.md), J3) | [lite], korak 378 |
| 1995 | **Grafika koja se preusmerava (RTG)**, CyberGraphX (1995) i Picasso96 (1996) na AmigaOS-u | Svaka grafička kartica radi sa svakim programom; sistem zna šta kartica ume | Neo RTG: jedan zapis mogućnosti, profili koji zasive ono što kartica ne može ([GRAPHICS.sr.md](GRAPHICS.sr.md)) | [lite] |
| 1997 | **Folderi na oprugu**, Mac OS 8 | Prevučeš fajl na folder, sačekaš, i on se otvori da ideš dublje | Ormar i sto | [lite] |
| 1997 | **Prošireni atributi**, BeOS fajl sistem (BFS), danas u Haiku-u | Ocena, oznake, datum snimanja i autor stoje na samom fajlu i mogu da se pretražuju, bez posebne baze | Atributi na NBPOS diskovima, koriste ih Album, Gramofon, Traži i Ormar ([BEOS-HAIKU.sr.md](BEOS-HAIKU.sr.md)) | [lite] |
| 2007 | **Brz pregled razmaknicom**, Mac OS X 10.5 | Vidiš bilo koji fajl bez otvaranja programa | U Ormaru, kroz tipove podataka | [lite] |

## Pristupačnost (obećanje, ne tvrdnja o jedinstvenosti)

Većinu ovoga imaju i drugi sistemi; ovde je zato što ga je vlasnik tražio kao čvrst deo plana, a ne kao dodatak. Koraci kodiranja 150 do 159 u [PROGRESS.md](PROGRESS.md). Sve je **[lite]**.

| Funkcija | Šta NBPOS radi | Stanje |
| --- | --- | --- |
| **Tema visokog kontrasta, ugrađena** | Svetla i tamna tema visokog kontrasta u sistemu tema od prvog izdanja desktopa, i za Neo DOS i ekrane pokretanja; palete bezbedne za daltoniste za Traku, pločice i grafikone | [lite], koraci 150–151 |
| **Rad samo tastaturom** | Svaki prozor, meni, Traka, Neo meni i svaka Neo Kit kontrola mogu se dosegnuti i koristiti bez miša; vidljiv okvir fokusa svuda; lepljivi tasteri, spori tasteri i miš sa tastature | [lite], koraci 152–153 |
| **Čitač ekrana (AT-SPI2)** | Neo Kit daje svakoj kontroli ime i ulogu preko **AT-SPI2**, iste magistrale pristupačnosti koju koriste Linux desktopi, pa **Orca** (GPL-2.0+) čita i Neo programe i programe iz Linux kutije; i ispis Neo DOS-a može da se izgovori | [lite], koraci 154–156 |
| **Skalabilna slova i interfejs** | Ništa nije vezano za piksele: interfejs se uvećava od 100 do 300 odsto, slova odvojeno od njega; vektorske ikone; veliki profil iz specifikacije to koristi | [lite], koraci 157–158 |
| **Mirno i čitljivo** | Manje pokreta poštovano svuda (već u planu za „povuci ekran”), zvučna upozorenja prikazana i na ekranu, titlovi za Dijanu i za video u pomoći, po želji slova prilagođena disleksiji (OpenDyslexic, OFL) | [lite], korak 159 |

## Za generaciju Z i one posle nje

Ono što mladi očekuju od računara, urađeno bez naloga, reklama i oblaka koji nije njihov. Većina toga postoji negde drugde, deo po deo; zajedno, lokalno i sa jednim jednostavnim licem, to je razlika NBPOS-a. Sve je **[lite]**.

| Žele | NBPOS daje | Strana |
| --- | --- | --- |
| Video pozive sa drugarima i razredom | **Sastanak** (Jitsi Meet), dovoljan je link, bez naloga | [TOGETHER.sr.md](TOGETHER.sr.md) |
| YouTube bez reklama i praćenja | **Kanal** (FreeTube), sa PeerTube-om u istoj listi | [TOGETHER.sr.md](TOGETHER.sr.md) |
| Strimovanje svojih igara, muzike, časova | **Emisija** (OBS Studio), **DJ pult** (Mixxx) | [TOGETHER.sr.md](TOGETHER.sr.md) |
| Beleške i planiranje kao u Notion-u i Obsidian-u | **DreamCatcher**: mapa uma, povezane beleške, brze beleške, laka tabla zadataka | [DREAMCATCHER.sr.md](DREAMCATCHER.sr.md), [EVERYDAY-APPS.sr.md](EVERYDAY-APPS.sr.md) |
| Školski rad kao u Google Classroom-u | **Školska klupa**, na sopstvenoj mreži škole | [EVERYDAY-APPS.sr.md](EVERYDAY-APPS.sr.md) |
| Deljenje sa telefonom i drugarima bez oblaka | **LocalSend** i **Syncthing** (već u veži sa telefonom iz specifikacije), KDE Connect | [FEATURES.sr.md](FEATURES.sr.md) |
| Muziku koja lepo izgleda | **Gramofon** sa vizualizacijama i skinovima | [EVERYDAY-APPS.sr.md](EVERYDAY-APPS.sr.md) |
| Bez čekanja | Cilj: **ispod 5 sekundi** od pokretača do radnog stola na NVMe SSD-u (današnja procena za referentni PC je 5–8 s, [FEATURES.sr.md](FEATURES.sr.md) odeljak 4; meri se na pravim PC-jima) | [REAL-PC-TEST.sr.md](REAL-PC-TEST.sr.md) |

## Kako dodati na ovu listu

Funkcija ide ovde samo kad možemo da navedemo šta joj je najbliže i jasno kažemo šta je drugačije. Ideje su dobrodošle kao issue; detalji svake funkcije ostaju na njenoj stranici ([FEATURES.sr.md](FEATURES.sr.md), [MULTI-MONITOR.sr.md](MULTI-MONITOR.sr.md), [NETWORK-DATA.sr.md](NETWORK-DATA.sr.md), [AMIGA.sr.md](AMIGA.sr.md)).
