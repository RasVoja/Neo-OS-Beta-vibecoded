# NBPOS lista mogućnosti

[English](FEATURES.md) · **Srpski** · Ažurirano 25. decembra 2026.

Jedna strana sa svim što NBPOS (Neo Boing Platinum OS) radi ili planira, sa oznakom obima. Detalji su u [STATUS.sr.md](STATUS.sr.md) (etape), specifikaciji (PDF) i stranama plana na kraju.

## Pravilo obima

**Jedan sistem, podeljen po verzijama.** Neo Boing Platinum OS na x86_64 i ARM-u preuzima sve iz ranije pune i pro verzije što softver može na današnjem hardveru. Cilj je da se sistem prvo dokaže na postojećoj platformi.

**Platforme: samo x86_64 i ARM.** Merila su Raspberry Pi 5 (minimum), PC sa AMD Zen 2 procesorom (referenca) i PC sa Intel Core 10. generacije; šta se od svakog očekuje je u odeljku 4.

Namenski Neo hardver koji ne postoji je odvojeni koncept (konceptni hardver). Nalazi se samo u poslednjem odeljku ove strane, a u dokumentima, video snimcima i primerima nosi vidljivu oznaku „koncept”, da se nikad ne pomeša sa onim što radi.

Oznake (u engleskoj verziji [done], [next], [1.0] do [1.3], [later], [concept]): **[gotovo]** radi i proverava se u CI-ju · **[u izradi]** gradi se sada · **[1.0]**, **[1.1]**, **[1.2]**, **[1.3]** planirano za tu verziju Neo Boing Platinum OS-a · **[kasnije]** posle 1.3, verzija još nije određena · **[koncept]** traži hardver koji ne postoji (konceptni hardver).

Pravilo za oznake: sve što ne traži Neo hardver dobija verziju za koju je planirano (**[1.0]**, osim ako ga roadmap stavlja u 1.1, 1.2, 1.3 ili kasnije) i može odmah da uđe u plan razvoja.

## Na prvi pogled

Osveženo 25. decembra 2026, na 5 % posla za 1.0 (ISO S-180). Prvi delovi se broje kao [gotovo] kad se danas mogu koristiti; ostatak koraka ostaje [1.0].

| Oblast | [gotovo] | [u izradi] | [1.0] |
| --- | --- | --- | --- |
| Jezgro i programi | Tvrđava na x86_64 (AArch64 u QEMU-u), SMP, NX/SMEP/UMIP, zidovi heap-a, SSE po niti, topli restart, profil Minimum, Kosač | Genode na seL4 | Obnova, Hronos, Brava |
| Pokretanje i drajveri | ISO za BIOS i UEFI, Secure Boot sa našim ključem, NVMe, SATA, USB 2/3 sa UAS-om, stikovi sa FAT/exFAT, čitanje NTFS-a, USB zvuk, Intel i Realtek LAN | Test mašina (miš, zvuk, svaki USB port, Marvell LAN), Arc ekran | Arc grafički drajver, Wi-Fi, Bluetooth, mrežne usluge |
| Radna površina | Prozori, traka menija sa grupama, meni na desni klik, Traka, pločice, 30 izgleda, efekti na procesoru, Snap i rasporedi, svi prozori odjednom, traka stanja, Neo DOS 0.7 (oko 370 naredbi) i Neo BASIC | Gestovi, mekši sto, osnova prozora (Neo Kit) | ceo Neo Kit, promena jezika uživo, Otvoreni prevod |
| Programi | Pero, NeoFilm (svoj prozor), Gramofon (Disk), Soba 2.5D, Kalendar, Tablica, Danas, računanje i jedinice, lista Testera, Instaler | Pero i NeoFilm do kraja 1.0, Gramofon i muzika | DreamCatcher, Putnik, Bioskop, NeoPhoto, Album, programi Linux kutije |
| Igre | Arena 22 (prvi deo) | | Naše Neo igre, Flatpak igre, Arkada |
| Muzika | Gramofon pušta WAV, Talas uređuje, redovi trekera, semplovi | Klavirski valjak, mikseta, radio, mali plejer | HippoPlayer, Hydrogen, beatmaker |
| Pomoć | F1 i F2 (uputstvo) u programima, HELP, MANUAL i LEARN u Neo DOS-u, beta priručnik | Pomoć za svaki program u njegovoj rundi | Program Pomoć sa slikama pravog ekrana |

## 1. Radi danas [gotovo]

- Jezgro Fortress se podiže na x86_64 i AArch64 (QEMU), sa serijskom konzolom i probom paljenja u CI-ju.
- Izuzeci procesora, sopstvene tabele stranica, zaštitna stranica steka, upravljanje celom fizičkom memorijom, hip jezgra, tajmer, raspoređivač sa prekidanjem.
- Programi u korisničkom režimu, svaki u svom adresnom prostoru; pad zaustavlja samo taj program, a okvir **Grim Reaper** u Neo DOS-u kaže koji, zašto i gde, sa njegovim **Guru Meditation** brojem (`GURU`, `GURU AGAIN`, `GURU OFF`); kad jezgro mora da stane, pokazuje miran okvir *Software Failure* sa brojem. *Inspirisano: Guru Meditation (AmigaOS 1.x, 1985), Grim Reaper (AmigaOS 4.0, 2006).* Vidi [AMIGA.sr.md](AMIGA.sr.md) A11.
- Imenovani portovi za poruke i sposobnosti (capabilities); prstenovi u deljenoj memoriji za velike poruke.
- Rust biblioteka za programe (`neo-rt`), ELF učitavač, programi se učitavaju sa slike diska.
- Servisi u korisničkom režimu: konzola, tastatura (PS/2, virtio-input), ekran (framebuffer), virtio blok uređaj sa fajl sistemom u koji se može pisati.
- Rasporedi tastature US, srpska latinica (č, ć, ž, š, đ) i srpska ćirilica (korak 374), prebacivanje sa Alt+Shift ili klikom na polje US / SR / СР na Traci.
- Neo DOS 0.6 sa volumenima BOOT: i DH0:, uređivanje reda i istorija, BOOTLOG, USB i PCI; WRITE, COPY, RENAME i DELETE na DH0: kad se sme pisati, ECHO > i >>, skripte (EXECUTE i `s/startup-sequence`), DATE i TIME, i mali alati za tekst: SEARCH, FIND, HEAD, TAIL, WC, SORT, UNIQ, TAC, NUMBER, CMP, HEXDUMP, uz CALC, REPEAT, WAIT, ALIAS, DU, NEWEST i CRC; džokere u DIR, COPY i DELETE, TOUCH, REPLACE, promenljive (`SET`, `$ime`), `IF`, `FOR` i uređivač redova `EDIT`.
- Prvi prozor koji se vuče mišem, pločice Sat, Merač i Kalkulator, crtane preko zadnjeg bafera (bez treperenja); Dijana na Traci, sa savetima posle greške i laku noć pri gašenju; Neo meni (O sistemu, Pomoć, Ponovo pokreni, Laku noć; Ctrl + oba Win tastera restartuje kao na Amigi); prozori se zatvaraju dugmetom za zatvaranje, umanjuju se na Traku i navedeni su na njoj, menjaju veličinu vučenjem ivica i ugla, a dupli klik na naslovnu traku ih uvećava.
- Pokretački hibridni ISO za BIOS i UEFI (GRUB, Multiboot2), proba u CI-ju sa SeaBIOS i OVMF.
- Radna površina na ekranu koji podesi pokretač (UEFI GOP ili VBE).
- USB tastatura i miš (xHCI, habovi, HID boot izveštaji, utikanje u radu na portovima i iza habova); sve PCI magistrale i visoki BAR-ovi; ACPI tabele (procesori, rutiranje prekida, gašenje).
- Proba Genode na seL4: neizmenjen Neo program radi kao Genode komponenta; server `neo_ports`.
- Vodič za saradnike, dvanaest početnih zadataka, GPLv3 ili novija.
- Dijanina korpa: DELETE čuva kopiju u korpi (BIN, RESTORE, EMPTYBIN); NVMe diskovi: Neo disk ili prazan disk se upisuje kao DH0:, drugi diskovi se nikad ne upisuju (umesto toga memorijski disk); USB 3 hubovi.
- Bluetooth adapteri se nalaze i imenuju (drajver u koracima 627 i 628, vidi [BLUETOOTH.sr.md](BLUETOOTH.sr.md)).
- Svaki procesor ima sopstveni blok (svoj broj, TSS i syscall stek), korak 126.
- Prozori i ekrani (koraci 127 do 130): svaki prozor čuva sopstvenu sliku, pa ga prevlačenje samo pomera; kutijica ekrana (ili Win+F) pravi od prozora sopstveni ekran, uvećan oštro na crnom, čija se naslovna traka povlači nadole da se iznad vidi Sto, a kutijica dubine (ili Win+M) ga šalje iza Stola; umanjeni prozori skliznu u svoje dugme na Traci i iskliznu nazad. *Inspirisano: ekrani AmigaOS-a, kutijica dubine i Amiga+M/N (Amiga, 1985); animacija umanjivanja u Windows 95 (PC, 1995).*
- Snimač ekrana i `TEMP:` (koraci 520 do 525, 2. decembar 2026): `GRAB` pravi sliku ekrana, `RECORD 60` ga snima dok radiš (nit u kernelu, do 10 slika u sekundi, QOI fajlovi), `scripts/rec-to-video.sh` pravi MP4; `TEMP:` (`T:`) je `RAM:t/`, prazan posle svakog restarta, fajlovi stariji od 24 sata se sami brišu, `TEMP CLEAN` ga odmah prazni. Sledeći su USB ključevi sa FAT32/exFAT, tasteri na Stolu i video kodiranje ([SCREEN-RECORDER.sr.md](SCREEN-RECORDER.sr.md)). *Inspirisano: `T:` u AmigaOS-u (Amiga, 1985), Grabbit (Amiga, 1987), Shift-Cmd-5 (macOS, 2018), QOI format (2021).*
- Izgled sa Trake (korak 151, 3. decembar 2026): malo dugme levo od `US` pokazuje boje sledećeg izgleda i jednim klikom prelazi na njega; Neo meni › Izgled i Win+L idu kroz sva tri izgleda (Neo Srebro, ICE, Roots), a Dijana kaže ime novog. Od koraka 382 i 383 Neo meni ima i *Pozadina* (Roots pozadine) i *Gramofon* (pločica sa gramofonom). *Inspirisano: šeme boja iz Windows 95 Plus! paketa (PC, 1995) i prekidač svetlo/tamno u macOS Control Center-u (2020).*
- **Pero (Quill), mali tekst procesor** (koraci 1600 do 1611 i Quill-ova polovina 766, kodirano u decembru 2026): Word i LibreOffice dokumente Quill sam otvara i snima, bez LibreOffice-a unutra; tri prikaza na F5 (Stranica, Nacrt, Oznake); obična beleška ostaje Markdown; srpsko deljenje reči na oba pisma, šabloni za dopis i seminarski; F8 pomoć bez modela, datumi u *Danas*; izvoz u PDF, EPUB, HTML. Vodič sa prednostima, DreamCatcher-om i LibreOffice-om (danas i plan): [QUILL-GUIDE.sr.md](QUILL-GUIDE.sr.md); promo tekst: [QUILL-PROMO.sr.md](QUILL-PROMO.sr.md).

## 1b. Tastaturne prečice i reset [gotovo]

USB i PS/2 tastature (PS/2 od 2. decembra 2026). **Meki reset koji treba zapamtiti je Shift + Alt + Alt**: drži bilo koji Shift i pritisni oba Alt tastera (levi Alt i desni Alt / AltGr), bilo kojim redom. To je Amigin Ctrl+Amiga+Amiga prebačen na tastere koje ima svaka PC tastatura, pa radi i kad je Win taster zaključan (gaming tastature) ili ga nema. Tvrdi reset je **levi Shift + desni Shift + Esc**. I ostale navike i dalje rade:

| Tasteri | Šta se desi | Poreklo |
| --- | --- | --- |
| **Shift + Alt + Alt** (bilo koji Shift, oba Alt tastera) | **Meki reset (glavni)** | Amigin Ctrl+Amiga+Amiga (Amiga, 1985), na svakoj PC tastaturi |
| Ctrl + Alt + Del | Meki reset | DOS, Windows |
| Ctrl + Win + Esc, Ctrl + levi Win + desni Win | Meki reset | Amigin Ctrl+Amiga+Amiga sa Win tasterom |
| **Levi Shift + desni Shift + Esc** | **Tvrdi reset**: čipset restartuje ceo računar, i uređaje | RISC OS stil |

Numerička tastatura nigde nije potrebna: cifre iznad slova kucaju iste cifre, a Del pored Home i End radi za Ctrl+Alt+Del.

Tasteri Stola (koraci 128 i 130), na svakoj tastaturi: pripadaju Stolu i nikad ne stižu prozoru u fokusu.

| Tasteri | Šta se desi | Poreklo |
| --- | --- | --- |
| Win+Tab (i Alt+Tab) | Sledeći prozor, i umanjeni (isklize iz Trake) | *Inspirisano:* Windows Alt+Tab (PC, 1990) |
| Neo + H | Umanji prednji prozor: sklizne u svoje dugme na Traci | *Inspirisano:* Hide u klasičnom Mac OS-u (Mac, 1988) |
| Neo + W | Zatvori prednji prozor (program se prvo pita) | *Inspirisano:* Cmd+W (Mac, 1984) |
| Neo + F | Prednji prozor postaje sopstveni ekran, i nazad | *Inspirisano:* sopstveni ekrani AmigaOS-a (Amiga, 1985) |
| Neo + M | Ekran napred ili iza Stola | *Inspirisano:* Amiga+M (Amiga, 1985) |
| Neo + N | Sto napred | *Inspirisano:* Amiga+N (Amiga, 1985) |

Ostale prečice: Alt+Shift menja raspored tastature (US, srpska latinica, srpska ćirilica). Dugme za jezik na Traci (levo od Dijane, korak 615) jednim klikom menja jezik radne površine: srpski i engleski, engleski, srpska latinica, srpska ćirilica (korak 372; i Neo meni › Jezik, gore Izgled › Jezik, `SETENV SAVE lang cyr`). Klik na sat pokazuje dan i datum. Win+E gasi sve efekte i vraća ih; `EFFECTS` u Neo DOS-u bira profil Isključeno, Mirno, Puno ili Po meri (koraci 425 do 428: snap do ivice, prstenovi koji nađu pokazivač, talas na klik, copper naslovne trake, Boing lopta).

## 2. U izradi [u izradi]

Redosled je vlasnikov plan od 5 % do 10 % (blokovi, vidi [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md#gde-smo)):

| Blok | Šta |
| --- | --- |
| 1 | Test mašina: miš, zvuk preko HDMI-ja i ploče, svaki USB port, Marvell LAN, CPU profili |
| 2 | Meniji, gestovi i fluidan sto (pravilo od 100 ms, polje Uradi…, poništavanje umesto pitanja) |
| 3 | Mekši sto: Candy, Noćni neon, Meko za decu, ikone na stolu i Kanta |
| 4 do 6 | Ideje iz MorphOS-a, osnova prozora (Neo Kit), Pero i NeoFilm do kraja 1.0 |
| 7 do 11 | Gramofon i muzika, DreamCatcher, Putnik, Bioskop i fotografije, pomoć |
| 12 do 16 | Provera System 7, delovi AROS-a i Scalos-a, Linux kutija, Arc ekran i grafički drajver, Bluetooth, štampa i skeniranje |

## 3. Planirano za 1.0 i kasnije [1.0]

**Sistem**
- Obnova (jedno potpisano A/B ažuriranje sa povratkom jednim klikom), Hronos (snimci, „vrati na juče”), Brava (privatnost po programu, dnevnik odlaznog saobraćaja), Vremeplov (rezervne kopije i vraćanje, ranije ime Čuvar, [BACKUP.sr.md](BACKUP.sr.md)), Traži (jedan lokalni indeks), Riznica (katalog programa otvorenog koda sa ponovljivom izgradnjom).
- Linux box (domen Aplikacije) za Flatpak i POSIX programe; Most (FEX/Box64, Wine, Proton) na ARM-u; Android soba (1.1).
- Nativni mrežni, zvučni i drajveri za skladište za uobičajen hardver; Linux kod drajvera samo u izolovanim komponentama.
- Neo Oživi: sistem sa USB ključa na starim 64-bitnim UEFI računarima i pločama klase Raspberry Pi 4/5, uz spisak proverenih računara.
- Komšiluk: slanje fajlova obližnjim računarima, pošta po komšiluku, pozajmica snage od većih računara sa NBPOS-om (Zadruga).
- RAD: u osnovnoj verziji, po nivoima ([RAD.sr.md](RAD.sr.md)).

**Mreža, drajveri i podaci** (dodato 28. novembra 2026; detalji u [NETWORK-DATA.sr.md](NETWORK-DATA.sr.md))
- **Ugrađeni mrežni servisi, u duhu tipova podataka:** prikaz veba kao sistemska usluga (WPE WebKit), udaljeni folderi preko FTP-a, SFTP-a, SMB-a i WebDAV-a montirani kao imenovane ikone diskova na stolu (Amiga stil: `NAS:`, `POSAO:`), lokalni WebDAV server po izboru, Flash sadržaj kroz Ruffle, Java programi (`.jar` duplim klikom) kroz OpenJDK i Otvoreni prevod desnim klikom. Koristi ih svaki program; Brava navodi svaki sa njegovim saobraćajem.
- **Samo drajveri koji trebaju (mount i devs):** drajver se pokreće tek kad se nađe njegov uređaj (u Tvrđavi to već važi za USB, virtio ulaz i disk); drajveri opisani u `DEVS:`, diskovi montirani namerno sa `MOUNT` i `ASSIGN`, uređaji utaknuti kasnije pokreću se u tom trenutku.
- **Kućne mreže i telefoni:** SMB i NFS za kućne foldere i NAS, Syncthing za sinhronizaciju bez oblaka, KDE Connect i LocalSend za telefon.
- **Baze podataka:** SQLite ugrađen za Ormar Pro, Pero, Rokovnik, Album i Traži; kasnije mali program za kućne spiskove; PostgreSQL i MariaDB kao opcioni serverski paket za napredne korisnike.
- **Dokazane ideje od 1982. do danas** (trenutno pokretanje, portovi u ARexx stilu, RISC OS folderi programa, Mac aliasi, BeOS atributi, Plan 9 montiranje i još): lista je u [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md#dokazane-ideje-od-1982-do-danas).

**Sto i ponašanje**
- Neo Kit (jedan toolkit, prekidač Lako/Pro), Lux (port za skripte u svakom programu), Tipovi podataka (preko 1.000 formata, dekoderi u pesku), Poništi svuda.
- Samo stil Retro i nivo Mirno, izgled Neo Srebro, tema Prvi Sto, srpski (latinica i ćirilica) i engleski (UK i US), glas i „Pitaj Neo” sa lokalnim modelima.
- **Pametno spuštanje [1.0]** (Smart Drop, jedinstvena mogućnost, dodato 28. novembra 2026): prevuci i pusti koje zna tip onoga što vučeš (Datatypes) i na odredištu, pre nego što pustiš, pokaže šta će se desiti; pretvara u letu (TIFF u JPEG za veb formular, URL u belešku sa vezom u DreamCatcher-u); **Polica** na ivici ekrana kao mesto za odlaganje između programa; bez = premesti, Ctrl = kopiraj, Alt = veza, Shift = pitaj; ikone programa na Traci primaju spuštanje. Neo Kit to daje svakom programu; programi iz Linux kutije dobijaju osnovno preko uobičajenih protokola za prevlačenje. Oko 4 čovek-meseca, koraci kodiranja 190 do 193 ([UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md)).
- Projekti (radni prostori zadataka u Lisa stilu, preimenovani da bi *zadatak* značio program koji radi), Blokovi (šabloni), nema dugmeta Sačuvaj, Skloni u stranu, taster Skok, univerzalni tasteri Premesti/Kopiraj/Svojstva/Ponovi/Poništi.
- **Jezik može da se menja dok sistem radi**, bez restarta i bez gubitka otvorenih dokumenata: iz stavke u traci menija i iz Podešavanja. Latinica i ćirilica se prebacuju odvojeno od jezika; raspored tastature je takođe odvojen. Programi prikazuju tekst samo iz jezičkih kataloga, nikad iz ugrađenih nizova. Programi iz Linux boxa prate promenu gde mogu, a mogu da traže restart. Promena uživo u svakom otvorenom prozoru je cilj za verziju 1.2, u planu (vlasnik, 10. decembar 2026); 1.0 ima izbor pri prvom paljenju, brzu promenu pored sata za novootvorene prozore i dvojezični Neo DOS (koraci 372 do 374 dole).
- **Otvoreni prevod [1.0]:** desni klik na dokument, veb stranu ili označen tekst (u Ormaru, Peru, Putniku, Listaj i Pismu), pa *Prevedi na…* i jedan od velikih svetskih jezika: engleski, španski, francuski, nemački, portugalski, italijanski, ruski, kineski, japanski, korejski, arapski, hindi, turski i drugi, a srpski gde postoji model. Prevod se otvara kao novi dokument pored originala i čuva raspored gde format to dozvoljava. Mašina je **LibreTranslate** (AGPL-3.0, na sopstvenom računaru) sa modelima **Argos Translate** (MIT), kao lokalni servis, prvo u Linux boxu. Jezički paketi se preuzmu jednom i zatim rade bez mreže. Ništa ne ide u Google Translate ni u bilo koji drugi servis u oblaku; Brava pokazuje da servis nema pristup mreži kad su paketi na mestu. LibreTranslate se isporučuje kao zaseban program zbog svoje licence; licence se ponovo proveravaju pre spajanja koda.
- **Povuci ekran [1.0]** (dodato 28. novembra 2026), po uzoru na Amigu: povučeš nadole naslovnu traku programa preko celog ekrana i ispod se vidi radni sto ili program iza njega; ekran ostaje gde ga spustiš. Dugme za dubinu, Super+M za sledeći ekran, tri prsta nadole na dodir. Po želji klizanje kao u Windows-u: prozori klize u Traku kad se umanje i izlaze iz nje kad se otvore, uz izbor Bez pokreta / Mirno / Živahno, i bez pokreta kad sistem traži manje pokreta. Radi se u kompozitoru (program preko celog ekrana je jedna površina koju on pomera), posle „bafera po prozoru”. Vidi [AMIGA.sr.md](AMIGA.sr.md) (A10) i [demo](html/sr/demo/neo-povuci-ekran.html).
- **Vidžeti kao ekran iza [1.0, Pro režim] (jedinstvena mogućnost)** (dodato 28. novembra 2026): u Pro režimu, u naprednim podešavanjima, vidžeti (Sat, Merač, Rokovnik, beleške, vreme) mogu da se zakače na sopstveni ekran, zasebnu površinu kompozitora između radnog stola i programa. Povučeš program nadole pokretom „povuci ekran” i vidžeti su tu; povučeš i ekran sa vidžetima i vidi se radni sto. Korisnik bira koji vidžet ide na koji ekran. Koliko znamo, nijedan današnji sistem ovo nema: macOS Dashboard (do 2019) je držao vidžete u zasebnom prostoru, a Windows ima tablu vidžeta koja klizne sa strane, ali nijedan nema sloj koji povučeš delimično i ostaviš gde si ga spustio. Isti posao u kompozitoru kao „povuci ekran”, plus strana podešavanja. Prikazano u [demou](html/sr/demo/neo-povuci-ekran.html) („Vidžeti kao ekran iza”).
- Dijana kao stanar i vodič koji ne smeta ([MASCOT.sr.md](MASCOT.sr.md)); još tri naša stanara (Prasence mangulica, Mačka, Šimpanza), biraju se u Neo meni › Stanar, koraci 620 do 623 ([RESIDENTS.sr.md](RESIDENTS.sr.md)).

**Aplikacije (prvo P0)**
- Ormar (fajlovi, dva panela), Domar (zadaci i temperatura), Mapa, Školjka, Neo BASIC, Pero, Abakus, Pismo (pošta), Putnik (veb), Album, Gramofon, Bioskop, Rokovnik, Ključar, Arkada (emulatori i boxovi, sa emulatorom Classic Mac-a: [SYSTEM7-REFERENCE.sr.md](SYSTEM7-REFERENCE.sr.md)), Vremeplov, Listaj.
- Dodato u novembru 2026: HippoPlayer kao audio engine, qBittorrent, Hydrogen i beatmaker, razmena sa trekerom ([MUSIC.sr.md](MUSIC.sr.md)); NeoFilm (video editor, zasnovan na Kdenlive-u), NeoPhoto (editor slika, zasnovan na GIMP-u i Inkscape-u) i Album (pregledač slika, zasnovan na gThumb-u) ([CREATIVE-APPS.sr.md](CREATIVE-APPS.sr.md)).
- Gotove slobodne igre preko Flatpaka u Linux boxu: SuperTuxKart, 0 A.D., Luanti (Minetest), Frozen Bubble, Battle for Wesnoth; Arkada sa MAME-om, DOSBox-om, ScummVM-om, RetroArch-om i Spectrum kutijom (Fuse); **Školsko zvono**, Neo školska avantura i omaž Spectrum igri *Skool Daze*, sa pitanjima iz Neo Škole ([GAMES.sr.md](GAMES.sr.md)).
- Svaki program pokazuje jednostavno ime i kaže na čemu je zasnovan, na splash ekranu, u „O programu”, u pomoći i u dokumentaciji ([APP-NAMES.sr.md](APP-NAMES.sr.md)).
- **Neo Boing Platinum OS za decu:** isti sistem sa profilom Dečja soba kao podrazumevanim, manjim skupom programa i zaključanim funkcijama za odrasle ([KIDS.sr.md](KIDS.sr.md)).

**Ideje, video i ljudi zajedno** (dodato 28. novembra 2026)
- **DreamCatcher [1.0]**, „Svaka ideja ima svoje mesto”: mapa uma, organizator dokumenata i pratilac toka rada u jednom. Ideje, fajlovi iz Ormara Pro, dokumenti iz Pera, veze i zadaci su čvorovi na tabli; ista tabla se vidi kao mapa, kao sadržaj (otvara se u Peru) ili kao spisak zadataka; Neo + D hvata ideju odasvud; više ljudi može menjati jednu tablu na lokalnoj mreži. Oko 8 čovek-meseci ([DREAMCATCHER.sr.md](DREAMCATCHER.sr.md)).
- **Kanal [1.0]:** YouTube i PeerTube bez reklama i bez naloga, desktop pandan NewPipe-a, prvo zasnovan na **FreeTube-u**, kasnije na yt-dlp i mpv. Zaseban program iz Riznice, jer YouTube-ovi uslovi ne dozvoljavaju takve plejere i može da prestane da radi.
- **Sastanak** (Jitsi Meet, video pozivi bez naloga), **Emisija** (OBS Studio, snimanje i strimovanje), **DJ pult** (Mixxx, DJ miksovanje), **PeerTube** u Kanalu.
- **Pero zajedno i DreamCatcher zajedno:** jedan dokument ili jednu mapu uma menja više ljudi na lokalnoj mreži u isto vreme, „Google Docs bez Google-a”, bez servera na internetu.
- **Svakodnevni programi po uzoru na omiljene** (Keep, Obsidian, Shortcut, Classroom, Dub, Sonique, AccuWeather, Discogs i IMDb, PDFGear, Icecream Ebook Reader, HandBrake): DreamCatcher beleške, režim grafa i zadaci, **Školska klupa**, **Vreme**, **Kolekcija**, Listaj sa PDF alatima i policom, **VideoCraft**, Gramofon sa žanrovskim kantama i vizualizacijama; prvo bez interneta i bez naloga, oko 20 čovek-meseci ([EVERYDAY-APPS.sr.md](EVERYDAY-APPS.sr.md)).
- **Jedan nivo, jedno polje, brzina kao obaveza, učenje u 1.0** (31. decembar 2026, koraci 1726 do 1738, [SYNTHESIS.sr.md](SYNTHESIS.sr.md)): jedna lestvica *Jednostavno, Obično, Stručno* umesto šest prekidača, jedno polje iza Win tastera da se sve nađe i uradi, svaka radnja sa imenom (meniji, tasteri, Neo DOS i Neo BASIC iz jednog spiska) i paketi tastera *Kao Word*, *Kao Photoshop*, *Kao Amiga*; budžet kašnjenja čuvan u CI-ju, prvo unos i prednji prozor, prozori koji odmah odgovore i *Zašto je sporo?*; *Pokaži mi* i laka mapa veština u 1.0, *Prvih 10 minuta* u svakom osnovnom programu i kartica tastera za štampu; *Neo obećanja* (šest brojeva po ISO-u pored Windows-a 11 i Linux-a) i znak koji kaže koliko se dobro fajl otvara.
- **Jedna kuća za svaku opciju, jedno polje za unos, budžet za prostor i za mirovanje** (1. januar 2027, koraci 1784 do 1801, [SHARED-UI-REVIEW.sr.md](SHARED-UI-REVIEW.sr.md)): svaka opcija definisana jednom i nacrtana isto u Podešavanjima, zupčaniku, *Više opcija…*, Brzom panelu i polju iza Win tastera, sa *šta radi* i *zašto je ovo podrazumevano*; biranje sa liste umesto slepog kruženja; jedno polje za tekst u svakom prozoru koje nikad ne baci znak a da ne kaže zašto, sa srpskim poljima za JMBG, PIB, račun 3-13-2 i datume; jedna gramatika klika (Enter, Esc, glagoli na dugmadima); delovi sistema najviše 7 % ekrana na 1080p, jedna gustina, Brzi panel od devet pločica; budžet za sto u mirovanju (*Miran kad ti miruješ*), start u slojevima, a u 1.1 jedna keš memorija i danju svetlo, noću tamno.
- **Pristupačnost** (visok kontrast, rad samo tastaturom, čitač ekrana preko AT-SPI2, skalabilan interfejs) i **šta dobija generacija Z**: [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md); koraci kodiranja 150 do 159. **Prvi prioritet sledeće runde kodiranja (31. decembar 2026): krupno slovo i jak kontrast u svakom programu, belo slovo na crnom (*Visok kontrast taman*), crn pokazivač sa belom ivicom i lupa, koraci 1500 do 1503**; zatim čitač ekrana, podešavanja tastature i miša, palete za daltoniste, tastatura na ekranu i test sa stvarnim korisnicima (1504 do 1510, Brajev red 1509 u 1.1), [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Pregled, poređenje i promo: [ACCESSIBILITY.sr.md](ACCESSIBILITY.sr.md).
- **Manje distrakcija, više rada i učenja** (31. decembar 2026, koraci 1580 do 1593): strana ima kraj i ništa ne kreće samo u Putniku i Bioskopu, lista *Pročitaj kasnije* van mreže, obaveštenja u paketima bez crvenih brojača, kartica *„Šta danas radiš?”*, sat za rad i pauzu, prekidač *Van mreže* i oznaka *Radi bez interneta* u Riznici, ekran `SPREMAN.` (upali pravo u Pero, Neo BASIC ili Neo DOS, kao Galaksija i C64), *Knjiga uz računar* sa vežbama, šabloni *Mala kancelarija* (faktura, ponuda, CV, kućni budžet sa PIB-om), oznake *Zabava sa ukusom* u Riznici i Arkadi i pravilo *„Bez mamaca”* sa proverom u CI-ju; u 1.1 *Moj dan na računaru*, *Neo časopis* svakog meseca, *Gledaj i nauči* u Bioskopu i režim ispita. Uzori: BBC Reith *informiši, obrazuj, zabavi* (1927) i kućni računari 80-ih. [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), [EASY-EVERY-DAY.sr.md](EASY-EVERY-DAY.sr.md).
- **Neo u pozadini** (31. decembar 2026, koraci 1714 do 1725, [BACKGROUND-ASSIST.sr.md](BACKGROUND-ASSIST.sr.md)): jedan prozor *Pomoćnici u pozadini* sa svim što Neo radi sam, jedna pravila za predloge (najviše 3 dnevno, uz svaki *Zašto?* i *Ne više ovo*), *Uradi sa ovim* nad bilo čim označenim (datumi, iznosi, tekući račun i uplatnica sa IPS QR kodom, adrese, veze, lokalni prevod), galerija gotovih poslova na srpskom, saveti za tastere i pretraga menija za profesionalce, programi spremni pre klika i poslovi samo dok PC miruje; u 1.1 *Ovo radiš često*, Zadatak koji nosi svoje nedavno i Fokus filteri po programu. Sve lokalno, bez AI iz oblaka i bez slika ekrana kao memorije. Moto: *"Radi tiho, pita pre, kaže zašto."*
- Šta najviše doprinosi zdravoj zabavi i učenju sa drugima i ograničenja Dečje sobe za sve ovo: [TOGETHER.sr.md](TOGETHER.sr.md).

**Piši, pošalji, pričaj** (dodato 28. novembra 2026; detalji, uzori i koraci u [WRITE-SEND-TALK.sr.md](WRITE-SEND-TALK.sr.md))
- **Pero u tri režima [1.0]:** običan tekst za brze beleške i kod, **Markdown WYSIWYG** kao podrazumevani, **HTML WYSIWYG** sa prikazom izvora pored strane; menja se jednim dugmetom ili sa Neo + 1/2/3. Izvoz u HTML, PDF i EPUB iz istog dokumenta. **Pošalji kao mejl** predaje dokument Pismu kao HTML mejl sa slikama u tekstu. Inspirisano sa: Dreamweaver (Macromedia, 1997), MetalWeb (Amiga, kraj devedesetih), RocketCake (Ambiera, 2010-te), Typora (2015).
- **Pismo [1.0]** (mejl program; raniji radni naziv Golub): WYSIWYG HTML pisanje istom WebKit mašinom, šabloni kao Blokovi, pregled priloga u samom pismu, lokalni nacrti koji se čuvaju dok kucaš, kašnjenje slanja od 30 sekundi, pravila i Lux port, folderi kao sačuvane pretrage. **Pošalji Neo korisniku** ide preko Razgovora kao živi fajl koji primalac menja. Inspirisano sa: YAM (Amiga, 1995), Iris (MorphOS, 2020-te), BeOS Mail (1998).
- **Razgovor [1.0]:** čet na lokalnoj mreži **bez naloga** (mDNS otkrivanje), GIF, JPG i PNG u tekstu, fajlovi prevuci-i-pusti pravo sa računara na računar (LocalSend protokol), šifrovano, teme i retro prozor; opcioni most ka XMPP-u ili Matrix-u za prijatelje van kućne mreže. Inspirisano sa: WookieChat (Amiga, 2000-te), Bonjour (Mac OS X, 2002), LocalSend (2022).
- **Školska klupa na školskoj mreži [1.0]:** učitelj vidi svaki računar u odeljenju, emituje ekran na sve monitore, deli i skuplja fajlove lokalno (ne preko interneta), a DreamCatcher zadaci stižu sa tihim obaveštenjem na učenikovom stolu; učenik uvek vidi kad se njegov ekran gleda. Inspirisano sa: Veyon (2017, ranije iTALC 2004), Google Classroom (2014).
- **Običan tekst, Markdown ili HTML:** običan tekst za beleške i kod; Markdown kao bolji kompromis za sve ostalo, jer ostaje običan tekst, AI ga prirodno piše, a Git ga poredi red po red; HTML kad dokumentu treba raspored ili ide kao mejl ili e-knjiga.
- Oko 24 čovek-meseca, koraci kodiranja 194 do 205; HTML demo i kratak video (SR i EN).

**Zadaci, temperatura i mape** (dodato 28. novembra 2026; detalji u [TASKS.sr.md](TASKS.sr.md) i [MAP.sr.md](MAP.sr.md))
- **Program koji radi je zadatak [1.0]:** ista reč u Domaru (monitor sistema), Neo DOS-u (`TASKS`, `STATUS`, `BREAK n`), Meraču, Bravi i Pomoći; *proces* samo u tekstu o jezgru i Linux kutiji. Inspirisano sa: AmigaOS Exec (Amiga, 1985), Windows Task Manager (1996).
- **Temperatura na Traci [1.0]:** tih termometar i jedan broj pored sata (toplije od procesora i grafičke kartice), siv, narandžast ili crven prema granici svakog dela; prelazak mišem za sve senzore, klik za stranu *Temperatura* u Domaru sa poslednjim satom i zadacima koji su pravili toplotu. U Pro režimu uključeno, u Lako isključeno. Čita se preko Linux `hwmon` (`k10temp` za referentni Zen 2 PC, `xe` za Arc B580, `cpu-thermal` na Raspberry Pi 5), kasnije ACPI u Tvrđavi. Inspirisano sa: BeOS Deskbar (1998), RISC OS ikonska traka (1987).
- **Mapa [1.0]:** OpenStreetMap mape bez interneta, rute peške, biciklom i kolima, pretraga bez naloga, GPX i KML fajlovi; **svaka adresa u svakom programu je mesto** (tip podataka adresa: klik je otvara u Mapi, Ruta odavde); Pošalji lokaciju u Razgovoru, mesta u Rokovniku i DreamCatcher-u, Umetni mapu u Peru i Pismu; **školski režim** sa zbornim mestima i mestima okupljanja za izlet preko Školske klupe. Inspirisano sa: OpenStreetMap (2004), Organic Maps (2021), OsmAnd (2010), Amiga tipovi podataka (1992), Apple data detectors (2007).
- Koraci kodiranja 206 do 209 (zadaci i temperatura, oko 4 čovek-meseca) i 210 do 214 (Mapa, oko 10 čovek-meseci).

**Iz MorphOS-a** (dodato 28. novembra 2026; sve inspirisano MorphOS-om, od 2002, sa drugim izvorima navedenim u [MORPHOS.sr.md](MORPHOS.sr.md))
- **ISO montiran desnim klikom [1.0]:** `.iso`, `.img`, `.dmg`, `.adf`, `.hdf` postaju ikona diska sa imenom, samo za čitanje, *Izbaci* za demontiranje; i `MOUNT` i `EJECT` u Neo DOS-u.
- **Arkada: čarobnjak za Amigu [1.0]:** legalni Kickstart ROM-ovi (ili besplatni AROS ROM), Workbench 3.1 ili 3.2 sa korisnikovih diskova, model, WHDLoad igre, sve sačuvano kao jedna kutija u Arkadi. Inspirisano i sa Amiga Forever (1997).
- **Meniji na dugmićima prozora [1.0]:** desni klik na dugme za zatvaranje, uvećanje ili spuštanje za *Spusti sve ostale*, *Pošalji pozadi*, *Preko celog ekrana*, *Premesti na › Monitor 2*, *Uvek na vrhu*, *Smotaj*.
- **Disk kao fajl [1.0]:** svaki disk i particija kao sirova slika u `DEVS:Diskovi/` za punu rezervnu kopiju i vraćanje, iza Brave i potvrde koja imenuje disk.
- **Traka putanje u Ormaru Pro [1.0]:** putanja kao dugmad, spuštanje na dugme premešta, desni klik za susedne foldere.
- **Emulacija u prozoru [1.0]:** svaki emulator u Arkadi u običnom prozoru sa oštrim pikselima, Neo + Enter za ceo ekran (E-UAE `screen_type=public`).
- **Isečci [1.0]** (istorija ostave, ranije *Zbirka*): poslednjih 50 kopiranih stavki na Traci, Neo + Shift + V, kačenje, nikad lozinke.
- Koraci kodiranja 215 do 221, oko 9 čovek-meseci.

**Još iz MorphOS-a 3.x i BasicWorks-a** (dodato 16. decembra 2026; vlasnik je tražio da učimo od PageBasics-a i CellBasics-a i da pročitamo release notes svih izdanja MorphOS-a; detalji, zasluge i srpski aspekt u [MORPHOS.sr.md](MORPHOS.sr.md), M8 do M16)
- **Pravopis u svakom polju za tekst [1.0]:** srpski na oba pisma, ekavica i ijekavica, engleski UK i US, u svakom Neo Kit polju; Uređivanje › Pravopis (F7), Podešavanja › Jezik i pravopis. Inspirisano: MUI provera pravopisa (MorphOS 3.12), Hunspell (2002).
- **Alati za stranu u Quill-u [1.0]:** sadržaj, obeleživači, unakrsne reference, komentari, fusnote, birač simbola i emodžija, boje iz dokumenta, šablon *Zvanični dopis*; meni Umetni. Inspirisano: PageBasics (MorphOS, 2026), Wordsworth (Amiga, rane 1990-e).
- **Tablica [1.0]:** DreamCatcher tabele dobijaju prikaz tablice sa formulama kompatibilnim sa Excel-om (IronCalc, Rust), valuta u dinarima, CSV i XLSX, *Otvori u Abakusu*; sopstvena stavka *Tablica* u start meniju. Inspirisano: CellBasics (MorphOS, 2026), MUIbase (Amiga, 1990-e).
- **Pretraga Podešavanja i *Podešavanja za ovo…* [1.0]**, **zdravlje diska i *Upiši na USB stik…* [1.0]** u Domaru i Ormaru Pro, **beleške uz fajlove [1.0]** (Amiga `FILENOTE`) u Ormaru Pro, i **Generalka**, svako četvrto izdanje Obnove samo sa popravkama (po uzoru na MorphOS 3.22, 2026).
- U 1.1: Quill i Tablica nativno otvaraju i snimaju DOCX, ODT, RTF, XLSX i ODS (korak 766); kontakti i kalendari kroz CardDAV i CalDAV (korak 767).
- **OS funkcije iz cele istorije MorphOS-a** (M17 do M24): **zaključan ekran** sa lozinkom na Win+Shift+L, Win+L ostaje za izglede (MorphOS 3.4, Windows XP), **pauziraj program** (`FREEZE`, MorphOS 2.1), **skripte za događaje** u `S:` (MorphOS 3.4), **svaki tekst na ekranu se kopira** (MorphOS 3.4), **arhive kao fascikle** u Ormaru Pro (Ambient, MorphOS 2.0; xadmaster, 1998), **`neo:` linkovi** ka stranama Podešavanja i fasciklama (MorphOS 2.7); u 1.1 **jedna tastatura i miš za dva računara** sa Wake-on-LAN (Synergy na MorphOS-u 3.6) i **snimač makroa** (Scribble, MorphOS 3.8).
- **Neo DOS komande i sistemska rešenja iz MorphOS-a:** `HASH` (provera SHA256 ISO-a u samom Neu), `TIMEIT`, `NEWER`, `PATHPART`, `TEE`, `REQUESTSTRING`, `REQUESTCHOICE`, `WAITFOR`, `BATTERY`, `NETSTAT`, `QUOTE` ([NEO-DOS.sr.md](NEO-DOS.sr.md) D12 do D19), TLSF alokator u Tvrđavi (MorphOS 2.0), i u 1.1 jedan interfejs za senzore (`sensors.library`, MorphOS 3.2).
- Koraci kodiranja 759 do 765, 768 do 773, 776 i 777 (1.0, oko 18 čovek-meseci), 766, 767, 774, 775, 778 i 786 udaljeni sto sa VNC serverom i RDP klijentom (1.1, oko 16,5 čovek-meseci). Vlasnik ih je sve usvojio 16. decembra 2026; gde koji ide u rasporedu kodiranja piše u [MORPHOS.sr.md](MORPHOS.sr.md). Samo dokumentacija, ništa nije kodirano.

**Jedan izgled, jedan kit** (dodato 28. novembra 2026; detalji i zasluge u [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md))
- **Sistemske klase kontrola [1.0]:** ListViewer (100 000+ redova), Kartice, Traka alata, Traka napretka, Pita grafikon u Neo Kit-u, iste u svakom programu. Inspirisano sa: MUI (Stefan Štuntz, Amiga, 1993), MUI 5 liste sa više kolona i sortiranjem za ListViewer (MUI 5.0-2016R1, AmigaOS 3 i 4, 2016), Enhancer Software (AmigaOS 4).
- **Još iz MUI 4 i MUI 5 [1.0]** (vlasnik, 10. decembar 2026): uređivanje u listi (F2), kartice koje otvaraš, zatvaraš i prevlačiš, lampice stanja, kontrola za link, jedan prozor O programu sa listom *Inspirisano sa* tog programa, rad u pozadini bez zamrznutog prozora, jedan birač boja sa paletom pirotskog ćilima, setovi dugmadi u temi (set *Iskra* za Jugonostalgiju); sve u Neo Kit-u, koraci 617 do 619, [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md) K33 do K40. Inspirisano sa: MUI 4 (MorphOS i AmigaOS 4, 2005 do 2015), MUI 5 (AmigaOS 3 i 4, 2016 do 2021), MorphOS 3.10 setovi dugmadi (2018).
- **SSH server kao folder [1.0]** (`sftp://`, `SSH:`), **sličice kao ikone [1.0]** preko Datatypes, **jedan server za obaveštenja [1.0]** (po uzoru na Ringhio, AmigaOS 4.1, 2008), **Neo ikone [1.0]** sa jednom osnovnom paletom od 16 boja i četiri veličine (po uzoru na MagicWB, Martin Hutenloher, 1993, i GlowIcons, 1999), **ikonifikuj na sto [1.0]** (AmigaOS 4, MorphOS), **jedan fajl teme [1.0]** za svaki program (po uzoru na MUI podešavanja).
- Koraci kodiranja 222 do 228, oko 11 čovek-meseci.

**Instaler i drajveri** (dodato 28. novembra 2026; detalji u [INSTALLER.sr.md](INSTALLER.sr.md))
- **NBPOS Instaler [1.0]:** pet ekrana; slika svakog diska sa particijama i imenima; *Pored Windows-a* sa klizačem, *Ceo disk* pošto otkucaš njegovo ime, ili *Ručno* sa uređivačem particija; ceo plan običnim rečenicama pre nego što se išta upiše; zapis za vraćanje; nikad sistemska Windows ni EFI particija. Inspirisano sa: Enhancer PartitionWizard (AmigaOS 4), MorphOS instaler, HDToolBox (1990), GParted (2004), Ubuntu Ubiquity i Boot Camp (2006).
- **Pregled hardvera i ponuda drajvera [1.0]:** svaki PCI, USB i ACPI uređaj označen kao radi, treba drajver iz Riznice ili još nije podržan; potpisani drajveri i firmver nude se sa izvorom i licencom; firmver uređaja preko fwupd i LVFS; najčešći firmver na živom štapiću. Inspirisano sa: Windows Update drajveri (1998), Ubuntu Dodatni drajveri (2008), fwupd i LVFS (2015).
- Koraci kodiranja 229 do 232, oko 10 čovek-meseci.

**Napredne funkcije** (dodato 28. novembra 2026; detalji i zasluge u [ADVANCED.sr.md](ADVANCED.sr.md))
- **Pokretanje sistema [1.0]:** **meni pri pokretanju** držanjem Esc ili oba dugmeta miša (bezbedno pokretanje, opširno pokretanje, prethodni sistem, *poslednji put kad je radilo*), po uzoru na Amiga Early Startup Control (Kickstart 2.0, 1990); **Neo uređivač pokretanja** za `S:Startup-Sequence` i `S:User-Startup`, sa sekundama koje svaki red košta, po uzoru na AmigaOS `Startup-Sequence` (1985).
- **Meni za start kao GRUB [1.0]** (korak 757, urađeno 16. decembra 2026): meni Neo loader-a je spisak sa svetlom trakom; strelice gore i dole, Home, End i Enter, odbrojavanje 10 sekundi, podrazumevana stavka, a tasteri sa brojevima i dalje odmah pokreću stavku; Windows i UEFI podešavanja firmvera su njegove stavke, a Neo meni na radnom stolu više nema *Restartuj u Windows* (na tom mestu *Restartuj računar (kroz BIOS)*). Inspired by: GRUB 2 (GNU, 2009), rEFInd (2012).
- **Meni za start u Neo izgledu [1.0]** (korak 806, urađeno 16. decembra 2026): meni za start Neo loader-a nacrtan u Neo bojama sa Dijaninim logom, svaka stavka na engleskom i srpskom, plava traka sa crvenom tačkom njenog šala, odbrojavanje kao traka; **K** (ili **C**) prebacuje na klasičan meni i pamti se; `DUALBOOT MENU NEO|CLASSIC|SWITCH`, traka menija › Neo › *Izgled menija za start (Neo / klasičan)*. Inspired by: rEFInd (2012), Haiku boot meni (2009), Apple Startup Manager (2006), GRUB gfxmenu (2009). Vidi [ADVANCED.sr.md](ADVANCED.sr.md).
- **Prozori i ekrani [1.0]:** **Stack & Tile** (Haiku, 2010-te), **poseban ekran** za program (Amiga posebni ekrani, 1985, koje je MorphOS zadržao), **sistemsko iscrtavanje fontova** uz FreeType i HarfBuzz i srpske kurzivne oblike.
- **Programi rade zajedno [1.0]:** **jedna skripta upravlja svakim programom** preko Lux portova, iz Neo DOS-a (`ADDRESS PERO ...`) ili Lua-e, sa snimačem *Gledaj me* (po uzoru na ARexx, Amiga, 1987, i AppleScript, 1993); **mrežno štampanje bez drajvera** kao ikone `PRT:` (IPP Everywhere, CUPS).
- **Folderi i mreža [1.0]:** **unija foldera koja se vidi** u Ormaru Pro i Bravi (Plan 9, 1992), **Neo mrežni disk** preko `p9fs` za NAS ili Raspberry Pi (Plan 9 9P, RISC OS ShareFS).
- **AxRT [1.0]:** AROS programi prevedeni iz izvornog koda rade kao Neo programi, bez emulatora (AxRT, AROS runtime za Linux). **Neo Starter Pack [1.0]:** pitanja pri prvom pokretanju i paketi iz Riznice (po uzoru na MorphOS paket Chrysalis i Ubuntu podešavanje pri prvom pokretanju). **Paketi po grupama i Riznica kao polica [1.0, 1.1]** (koraci 878 do 884, [NIXOS.sr.md](NIXOS.sr.md)): instaler pita *Šta da instaliram* po grupama (Kancelarija, Učionica, Igre, Retro…), Riznica dodaje i uklanja jednim klikom kao biblioteka igara, programi čuvaju generacije koje možeš ponovo da pokreneš iz Restarta, *Probaj* pokreće program bez instaliranja. Inspirisano: NixOS (2003/2006), Steam biblioteka (Valve, 2003).
- Koraci kodiranja 233 do 244, oko 22 čovek-meseca.

**Neo DOS naredbe iz AmigaDOS-a i MorphOS-a** (dodato 28. novembra 2026; detalji i zasluge u [NEO-DOS.sr.md](NEO-DOS.sr.md))
- **Iz AmigaDOS-a (1985 i 2.0, 1990) [1.0]:** `ASSIGN` sa `ADD`, `PREPEND`, `REMOVE`, `DEFER`, `PATH`, plus `SAVE` i `LOAD`; šabloni sa `NAREDBA ?`; šabloni `#?` i `~(...)`; `CHARSETCONVERT` sa srpskim kodnim stranama; `ASK` sa `IF WARN`, `ELSE`, `ENDIF`; `CHANGETASKPRI`.
- **Iz MorphOS-a [1.0]:** `MOUNT SSH:`, `SMB:`, `P9:`; `MIRROR` koji prvo pokaže plan; `AUTOMATE` za otvorene programe; `NTP`; `PING`, `ROUTE`, `TRACE`.
- Koraci kodiranja 245 do 250, oko 5 čovek-meseci.

**Više u svakom programu, ne više programa** (pravilo od 28. novembra 2026; detalji i zasluge u [MORE-IN-EACH.sr.md](MORE-IN-EACH.sr.md))
- **Pravilo:** prvo proširi program, pa tek onda dodaj novi. Jedan Pregledač sa **dva web motora** (WebKit, i Servo ili Gecko po kartici kad stranica ne radi; po uzoru na Odyssey na MorphOS-u i Edge IE režim, 2021); **u 1.2 Pregledač ima tri motora ovim redom: prvi WebKit (najbrži), drugi Gecko, treći Chromium kao poslednja rezerva**, prvi samo na sajtovima gde se pokaže da najbolje prikazuje stranice; podrazumevani pretraživač je bez AI odgovora (Mojeek, uz DuckDuckGo NoAI kao brzi izbor u istom meniju i SearXNG kao dodatni izbor), nikad Google kao podrazumevani (vlasnik, 10. decembar 2026; parole za promociju *End of Web Wars* i *Mirno pregledanje, tvoja pravila*, druga dodata 12. decembra 2026, vidi [NEO-ZEN.sr.md](NEO-ZEN.sr.md); ceo Pregledač na jednoj strani: [BROWSER.sr.md](BROWSER.sr.md)); **Arkada** sama bira ScummVM ili **FinalBurn Neo** (po uzoru na MorphOS paket Chrysalis i RetroArch, 2010).
- **NeoPhoto režim pikselske umetnosti** sa ograničenim paletama i RAW uvozom (po uzoru na Deluxe Paint, Amiga, 1985, GrafX2, 1996, i SilkRAW na MorphOS-u); **Gramofon Produkcija** sa sintisajzerom, step sekvencerom i trekerom (po uzoru na ProTrekkr i Amiga trekere od 1987); zasebni Treker i bitmejker ulaze u nju.
- **Domar, kartica Čišćenje, „Neo Metlar”** (po uzoru na WitchCleaner na MorphOS-u i BleachBit, 2008); **DreamCatcher tabele** sa vezama i bez SQL-a (po uzoru na MUIbase, Amiga, 1990-te); **Zaključaj folder** desnim klikom, šifrovano preko fscrypt (po uzoru na GiCryptoFileX na AROS One i Windows EFS, 2000).
- Koraci kodiranja 251 do 257, oko 16 čovek-meseci.

**Neo BASIC raste; tema ICE Look** (dodato 29. novembra 2026; detalji i zasluge u [NEO-BASIC.sr.md](NEO-BASIC.sr.md) i [THEMES.sr.md](THEMES.sr.md))
- **Iz SuperBASIC-a (Sinclair QL, 1984) [1.0]:** `DEFine PROCedure` i `FuNction` sa `LOCal`, petlje `REPeat` sa imenom sa `EXIT` i `NEXT`, `FOR` preko opsega, `SELect ON`, sečenje sa `TO`, ključne reči koje smeš da skratiš prikazane velikim slovima, `WHEN ERRor`.
- **Iz Toolkit II (QJump, od 1986) [1.0]:** `OPEN_NEW`, `FOPEN` i podaci o fajlu, direktan pristup, `WCOPY`, `WDEL`, `WREN` po šablonu, `PRINT_USING` i `FDEC$`, `EX`, `JOBS`, `RJOB`, `ED`, `ALTKEY`, `ERR_xx`, `EXTRAS`; matrice po QL Math Package-u.
- **Iz NextBASIC-a (ZX Spectrum Next, od 2017) i BASIC-a 65 (MEGA65, 2020, iz Commodore BASIC-a 7.0, 1985) [1.0]:** `DEFPROC`, `DO`/`LOOP`, `TRAP`, `HELP` posle greške, podeljeni uređivač sa 40/64/85 kolona, `RENUM` koji ispravlja reference, `SPRITE` sa `SPRITE EDIT` u NeoPhoto-u, `PLAY` preko Gramofona, naredbe sa tačkom za Neo DOS, **taster za zamrzavanje** u Neo BASIC-u i Arkadi (po MEGA65 Freezer-u i Multiface-u, 1986).
- **ICE Look [1.0]:** izborna tema po QL ICE-u (Eidersoft, 1985) i QJump Pointer Environment-u: boje papira, mastila, trake i okvira, palete ICE 4 i ICE 8, četvrtasti prozori sa gedžetima Pomeri, Veličina, Uspavaj i Esc, font Neo QL. **SymbOS Look [1.0]:** sivi ispupčeni prozori, dugme Start i traka zadataka, kompaktne ikone, po SymbOS-u (Prodatron, Amstrad CPC, 2006). Iz SymbOS-a i: **pločice kao zasebni zadaci** koji sa stolom razgovaraju porukama, i prozori opisani kao podaci.
- Koraci kodiranja 258 do 269, oko 20 čovek-meseci. Bez novih programa. **Ceo Neo BASIC je u 1.0** (vlasnik, 18. decembar 2026), sa 815, 865 i 866; u 1.1 i 1.2 važi pravilo *sve iz DOS-a, GUI-ja i BASIC-a*.

**Neo BASIC u Hollywood stilu, vizuelno kodiranje, mapa uma postaje program** (dodato 30. novembra 2026; detalji i zasluge u [NEO-BASIC.sr.md](NEO-BASIC.sr.md), odeljci 9 do 11, i [DREAMCATCHER.sr.md](DREAMCATCHER.sr.md))
- **Iz Hollywooda (Airsoft Softwair, Amiga, 2002; Lua VM 2006) [1.0]:** slike, zvuci, video i dugmad kao objekti sa brojem ili imenom, slojevi koji se sami iscrtavaju, prelazi jednom reči (`SHOW 2 WITH "crossfade"`), događaji umesto vrtenja u petlji (`ON CLICK`, `EVERY 20 MS`, `WAIT EVENTS`), tabele i funkcije kao vrednosti (po Lui, 1993), jedan fajl sa svim slikama unutra, `MAKE APP` za NBPOS na x86_64 i ARM-u i za druge sisteme, Neo BASIC Player, sandboks pa program nikad ne ruši sistem, formulari sa Neo Kit kontrolama (po RapaGUI-ju), dvostruki bafer, SVG i video u slojevima.
- **Vizuelno kodiranje [1.0]:** isti program kao tekst, blokovi (po Scratchu, 2007, i Blocklyju, 2012), tok (po AmigaVisionu, Amiga, 1990, i DRAKON-u, 1986), pozornica (po Hollywood Designeru, Amiga, 2004, i CanDo-u, Amiga, 1989), list događaja (po Klik & Play-u, 1994) i putanje (po AMAL-u u AMOS-u, Amiga, 1990), sa živim vrednostima dok radi.
- **Od DreamCatcher mape do programa i nazad [1.0]:** čvorovi postaju procedure, čvorovi *Kad*/*Pitaj*/*Prikaži* postaju događaji i komande, tok rada postaje mašina stanja; svaki program može da se prikaže kao mapa; u Dečjoj sobi mapa od slika postaje blokovi.
- Koraci kodiranja 510 do 518, oko 16 čovek-meseci, verzija 1.0 (od 18. decembra 2026). Bez novih programa.

**Ideje iz OS-9** (dodato 29. novembra 2026; detalji u [ADVANCED.sr.md](ADVANCED.sr.md))
- **[1.0]:** svaki drajver i biblioteka je modul koji se proverava po zaglavlju, kontrolnom zbiru i potpisu pre učitavanja (po CRC-u modula u OS-9, Microware, 1979), što čita i provera drajvera u Instaleru; jedna deljena kopija sa brojačem veza u kartici *Moduli* u Domaru i Neo DOS `MDIR`; imenovani deljeni podaci između pločica (po modulima podataka u OS-9); zadaci u grupama Sistem, Tvoji i U pozadini, `PROCS`; starenje prioriteta da posao u pozadini nikad ne gladuje.
- Koraci kodiranja 270 do 273, oko 6 čovek-meseci.

**Handleri, podešavanja, ažuriranja, brzina i zabava** (dodato 29. novembra 2026; detalji i zasluge u [NEO-DOS.sr.md](NEO-DOS.sr.md), [ADVANCED.sr.md](ADVANCED.sr.md), [INSTALLER.sr.md](INSTALLER.sr.md), [EASTER-EGGS.sr.md](EASTER-EGGS.sr.md), [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), [GAMES.sr.md](GAMES.sr.md))
- **Imenovani U/I handleri u Neo DOS-u [1.0]:** `>NIL:` baca izlaz, `PIPE:` spaja dva zadatka, `TCP:host:port` i `UDP:host:port` pretvaraju mrežnu vezu u fajl, uz Bravu koja prvo pita. Inspirisano: AmigaDOS `NIL:` (1985) i `PIPE:` (AmigaOS 1.3, 1988), handler `TCP:` iz AmiTCP-a (Amiga, 1990-e), Plan 9 `/net` (Bell Labs, 1992).
- **SPEAK i Pročitaj naglas [1.0]:** `SPEAK "tekst"` i `>SPEAK:` u Neo DOS-u, *Pročitaj naglas* na desni klik na bilo koji tekst u Peru, Pismu, Listaj i Pregledaču; samo lokalni glasovi (Piper, espeak-ng). Inspirisano: AmigaOS `SAY` i handler `SPEAK:` (Commodore, 1985).
- **Tvoja podešavanja su ENV:, čuvana i vraćana [1.0]:** sistem je potpisan sloj samo za čitanje, pa je tvoje ono što su dokumenti i podešavanja; svaki program čuva podešavanja u svom izolovanom `ENV:` folderu, čuva se poslednjih 10 verzija za vraćanje jednim klikom, Vremeplov prvo bekapuje `ENVARC:`, Syncthing može da ga nosi na tvoje ostale računare, a ažuriranje ga nikad ne dira. **Prvi deo u ISO-u (koraci 134 do 136):** `SETENV`, `SETENV SAVE`, `GETENV`, `ENV`, `ENVARC` u Neo DOS-u, `ENVARC:` se učitava pri pokretanju i zaštićen je od brisanja. Inspirisano: AmigaOS `ENV:` i `ENVARC:` (AmigaOS 2.0, 1990), NixOS generacije (2006).
- **Obnova na Grunch način [1.0]:** *Šta je novo* jednostavnim rečima i jedno dugme *Ažuriraj*; izdanja izvornih projekata i Neo zakrpe građeni i potpisani zajedno; diferencijalno preuzimanje samo promenjenih blokova. Inspirisano: Grunch (MorphOS, oko 2012), OSTree statičke delte (2012).
- **AutoTune [1.0]:** prava verzija za ovaj procesor pri instalaciji (x86-64-v2/v3/v4, ARMv8.2), prepoznavanje mogućnosti procesora u radu (AVX2, AVX-512), izborna PGO ponovna gradnja posle oko 24 sata upotrebe, čuvana pored originala, i GPU računanje za sličice i medije. Inspirisano: Apple Rosetta 2, prevod unapred (2020), Android ART, prevođenje po profilu (2016).
- **Čuvari ekrana iz Skrivene škrinje [1.0]:** Boing, leteći tanjiri iz Plana 9, Vitez, tronožac Ulla i Pesnik haikua kao čuvari ekrana i slike u mirovanju; desni klik na sto › *Čuvar ekrana*, ili `BLANKER BOING` u Neo DOS-u. Inspirisano: Amiga Blanker commodity (AmigaOS 2.0, 1990), After Dark (Berkeley Systems, 1989).
- **Vidžet vesti sa izvorima koje ti biraš [1.0]:** izvori u kategorijama koje sam praviš (*Škola*, *Grad*, *Nauka*), **red za čitanje bez interneta** (članci se preuzmu dok ima veze i čitaju kasnije, i u vozu) i **filter po ključnim rečima** koji sakriva ili ističe vesti po rečima koje zadaš; i dalje bez guranja, bez preporuka, bez propagande; korak 284 (prvi deo kodiran: `VESTI` čita sačuvan izvor), proširen koracima 1511 do 1518: OPML uvoz i izvoz, isti događaj iz više izvora grupisan na tvom računaru (1.1), linkovi bez praćenja, prozor i pločica u Neo izgledu, *Pročitaj naglas*, sažetak na zahtev (1.2); oko 1 + 7,3 čovek-meseci; demo u [demo/neo-news-demo.html](demo/neo-news-demo.html). Inspirisano: AmRSS (AmigaOS, 2008; detalj treba proveriti) i RSS čitači kao NetNewsWire (2002).
- **Pravila ICE Look-a u tamnoj i kontrastnoj temi [1.0]:** ivice od najmanje 3 piksela, beli tekst na dubokoj crnoj, jedan crveni ili narandžasti akcenat fokusa, četvrtasti uglovi; ICE Look i SymbOS Look ostaju zasebne teme. Inspirisano: QL ICE (Eidersoft, 1985) i QJump Pointer Environment (1986).
- **Potjera [1.3]:** originalna borbena vožnja, jurnjava i zaustavljanje automobila u bekstvu. Inspirisano: Chase H.Q. (Taito, 1988, i nastavci iz 1992), Road Blasters (Atari Games, 1987).
- **Zašto radi na svakom PC-ju:** Amithlon (Haage & Partner, 2002) i Umilator (početak 2000-ih) već su pokretali Amiga sistem iznad malog Linuxa koji je radio samo hardver; NBPOS je nativni OS iznad Linux HAL-a, ne desktop unutar Linuxa ([ADVANCED.sr.md](ADVANCED.sr.md)).
- Koraci kodiranja 274 do 285, oko 18 čovek-meseci (Potjera se računa odvojeno, oko 14). Bez novih programa.

**Još šest izgleda** (dodato 29. novembra 2026; detalji i zasluge u [THEMES.sr.md](THEMES.sr.md) i [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md))
- **Ambient Look [1.0]:** sive metalne površine, zaobljeni prozori sa gradijentom, Traka kao panel pri dnu. Inspirisano: Ambient (MorphOS Team, MorphOS, početak 2000-ih; godinu treba proveriti).
- **Workbench Look [1.0], sa AROS varijantom:** sivo i plavo, ravne zakošene ivice, font Neo Topaz, pozadine sa šarom, izborni meniji na desno dugme. Inspirisano: AmigaOS Workbench 3.1 (Commodore, 1994), AROS (otvoren kod, od 1995).
- **AmigaOS 4 Look [1.0] (Reaction):** 24-bitne ikone, providni prozori, gedžeti u Reaction stilu, dok. Inspirisano: AmigaOS 4.1 (Hyperion, 2008), ReAction i AmiDock (AmigaOS 3.5, 1999).
- **Zlatni ormarić [1.0]:** crno-zlatni arkadni izgled, ikone savršene do piksela, krupniji elementi i navigacija fokusa gejmpedom u svakom Neo programu. Inspirisano: Neo Geo MVS i AES (SNK, 1990).
- **GEOS Look [1.0] („retro lako”):** mali prozori, crno-belo ili četiri boje, šare za popunu, stranice fajlova, najlakši izgled za Raspberry Pi 5 ili stari PC. Inspirisano: GEOS (Berkeley Softworks, Commodore 64, 1986).
- **Iz GEOS-a, za vlasnike Commodore-a (usvojeno 23. decembra 2026, koraci 1066 do 1079):** albumi isečaka u Isečcima, dodaci stola u svakom programu, spajanje pošte, editor bitmap fontova, nivoi korisnika (1.1); Commodore 64 kutija u Arkadi sa GEOS čarobnjakom, most iz Ormara do C64 Ultimate-a, Ultimate 64 ili MEGA65, otvaranje i pretvaranje geoWrite i geoPaint fajlova (1.2); režim Strana u Peru, sopstvene forme u Kolekciji, bilo koji uređaj kao pokazivač, FreeGEOS u Arkadi (1.3); i promocija među vlasnicima Commodore-a. Pravi GEOS se nikad ne isporučuje: donosiš svoje diskove. Vidi [GEOS-PROPOSAL.sr.md](GEOS-PROPOSAL.sr.md). Inspirisano: GEOS 64 i njegovi kancelarijski programi (Berkeley Softworks, Commodore 64, 1986. do 1988), GeoWorks Ensemble (GeoWorks, PC, 1990), FreeGEOS (od 2016), GDOS64 (Markus Kanet, 2026), GeoUltra (Xander Mol, 2026), C64 Ultimate (Commodore, 2025).
- **Spectrum Look [1.0]:** crni ekran, 15 Spectrum boja, atributske ćelije 8 x 8, okvir ekrana kao ram, BRIGHT za naglasak, meni 128 sa duginim prugama, Next režim sa 256 boja i 80 kolona; sudar atributa kao skriveno uskršnje jaje `CLASH`. Inspirisano: ZX Spectrum 128 (Sinclair Research, 1985 u Španiji, 1986 u Britaniji), ZX Spectrum Next (SpecNext, Kickstarter 2017, isporuka 2020).
- Koraci kodiranja 304 do 309, oko 5 čovek-meseci. Bez novih programa: svaki izgled je jedan fajl teme.

**Još devet izgleda: Windows, Linux i Atari TOS** (dodato 29. novembra 2026; detalji i zasluge u [THEMES.sr.md](THEMES.sr.md) i [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md))
- **Siva kancelarija [1.0]:** sive 3D ivice, plave naslovne trake, kompaktni prozori, klasičan meni u jednoj koloni, bez sjaja, za one koji dolaze sa NT-a i 2000-ke. Inspirisano: Windows NT 4.0 (Microsoft, 1996), Windows 2000 (Microsoft, 2000).
- **Staklo [1.0]:** izborne naslovne trake od mat stakla, zaobljeni uglovi, dubina, živi pregledi prozora na Traci; samo vizuelni elementi, ne ceo Aero sistem. Inspirisano: Windows Vista Aero (Microsoft, 2007), Windows 7 (Microsoft, 2009).
- **Retro prozor [1.0, niži prioritet]:** 16 VGA boja, ravno sivo, grupe programa, varijanta 95/ME. Inspirisano: Windows 3.1 (Microsoft, 1992), Windows 95 (Microsoft, 1995), Windows ME (Microsoft, 2000).
- **Čisto sivo [1.0]:** kompaktno sivo sa zelenkasto-sivim izborom, dva panela, tri menija, Linux programi se najbolje uklapaju. Inspirisano: GNOME 2 (2002), Clearlooks (2005), MATE Desktop (od 2011).
- **Meki dok [1.0]:** moderno i blago, zaobljeni uglovi, dok pri dnu, birač rasporeda Trake. Inspirisano: Zorin OS (Zorin Group, od 2009), Ubuntu sa Ubuntu Dock-om (Canonical, 2017).
- **Inje [1.0]:** animirano i stakleno, zamućeni paneli, pokretač preko celog ekrana, dva režima doka. Inspirisano: Deepin Desktop Environment (Deepin, izgled iz 2015; treba proveriti).
- **GEM Look [1.0]:** sivi ili zeleni sto, crno-beli GEM prozori, ravne ivice, meniji koji se spuste na dodir. Inspirisano: Atari TOS 1.x i 2.x sa GEM-om (Atari Corp. i Digital Research, 1985 do 1993).
- **MiNT Look [1.0]:** moderniji TOS sa 3D objektima, ikonama u boji i iconify-jem. Inspirisano: FreeMiNT sa N.AES i XaAES (od 1998; treba proveriti), AES 4.1 (Atari Falcon, 1992 do 1993).
- **Štamparski sto [1.0]:** čista bela strana na sivoj podlozi, lenjiri, precizni paneli alata za DTP rad. Inspirisano: Calamus (Ditek i DMC, Atari ST, 1987).
- Windows izgledi imaju Neo imena, jer su Windows, Luna i Aero Microsoft-ova imena. Koraci kodiranja 316 do 324, oko 6 čovek-meseci. Bez novih programa: svaki izgled je jedan fajl teme.
- **Prelazak sa Windows-a (usvojeno 24. decembra 2026, koraci 1353 do 1358, [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md)):** jedan Neo Vodič prenosi fajlove, obeleživače i savete za programe sa Windows particije i popravlja stare tekstove u Windows-1250 i 1251 [1.0]; srpska latinica i ćirilica na tastaturi od prvog ekrana, menjaju se kao u Windows-u [1.0]; dva rasporeda, *Klasični Neo* (podrazumevano) i *Windows raspored*, za svaki izgled [1.0]; izgled **Svetlo okno** za ljude sa Windows 10 i 11 [1.0, niži prioritet]; Neo izgrađen iz recepta, svoj ISO iz svog Recepta i bezbedno *Primeni* sa Stanjem sistema i tačkom povratka [1.1]. Samo sopstveni dizajn, bez Microsoft i AnduinOS slika. Inspirisano: AnduinOS 2.0 (Anduin Xue, Aiursoft, na Ubuntu 26.04, 2026), Windows Easy Transfer (Microsoft, 2007), NixOS (2006).

**Tri konzolna izgleda, skinovi Arkadne sale i konzole u celom sistemu** (dodato 29. novembra 2026; detalji i zasluge u [THEMES.sr.md](THEMES.sr.md), [GAMES.sr.md](GAMES.sr.md) i [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md))
- **Lila kontroler [1.0]:** meka lila i svetlosiva, okrugla dugmad u četiri boje kontrolera (uvek sa tekstom), L i R menjaju kartice, izborna pozadina nagnutog poda. Inspirisano: Super Famicom i Super Nintendo (Nintendo, 1990. i 1991), Mode 7 (1990).
- **Turbo crna [1.0]:** crno sa oštrim uglovima, jedna tema sa režimom 8 bita (crveni akcenat, mreža) i režimom 16 bita (plavi akcenat, hromirane naslovne trake), kontroleri sa tri i šest dugmadi. Inspirisano: Sega Master System (Sega, 1985/1986), Mega Drive / Genesis (Sega, 1988/1989).
- **Noćna mačka [1.0]:** crno i crveno-narandžasto sa ljubičastom varijantom, teške ivice, maska tastature koja pokazuje prečice programa u prvom planu. Inspirisano: Atari Jaguar i njegove maske za tastaturu (Atari Corp., 1993), Virtual Light Machine (Jeff Minter, 1995).
- **Skinovi Arkadne sale [1.0]:** izgled Sale se bira odvojeno od teme sistema: Platina, Zlatni ormarić (Neo Geo), Srebrni daljinski (CDTV), Plavi disk (CD32), Lila kontroler, Turbo crna, Noćna mačka; po želji prati policu koju otvoriš. Inspirisano: sistemske teme EmulationStation-a (2012), Neo Geo MVS (SNK, 1990), Amiga CDTV (1991) i CD32 (1993).
- **Konzole u celom sistemu [1.0]:** konzolne igre se prepoznaju po sadržaju, *Igraj u Arkadi* iz Ormara, pravi slobodan motor za svaku konzolu, provera korisnikovog BIOS-a, kontroleri u rasporedu konzole. Inspirisano: datatipovi (AmigaOS 3.0, 1992), libretro baza (od 2010).
- **Poštovanje konzolnih brendova:** samo paleta, raspored i osećaj; Neo imena; bez logotipa, fontova, zvukova i zaštićenih imena; bez PlayStation izgleda. Koraci kodiranja 376 do 381, oko 6 čovek-meseci. Bez novih programa.

**Retrofutura: Mesingana radionica i Anarho, deljenje i Biblioteka** (dodato 30. novembra 2026; detalji i zasluge u [RETROFUTURE.sr.md](RETROFUTURE.sr.md))
- **Mesingana radionica [1.0]:** steampunk izgled u mesingu, bakru, orahu i zelenom staklu; dugmad-ventili i zupčanici, traka napretka kao manometar, pokazivač-zupčanik, Merač sa manometrima, Sat kao džepni sat, mesingani Vremeplov, efekti pare i opruge (gase se sa *Manje pokreta*). Inspirisano: steampunk (K. W. Jeter, 1987), ilustracije Žila Verna (1860-e), Bebidževa Mašina razlike (1822).
- **Anarho [1.0]:** crveno-crni sajberpank izgled sa šablon-pismom, trakom napretka kao signalnom linijom, kratkim „glitch” efektima i linijama skeniranja (uz *Manje treptanja*) i pozadinama-zinovima. Inspirisano: crveno-crna zastava anarhosindikalizma (1930-e), pank zinovi (1970-e), sajberpank (*Neuromanser*, 1984).
- **Dodaj dalje [1.0]:** režim Ormara i Razgovora: kartice na lokalnoj mreži, šifre od tri reči za direktan šifrovan prenos, Syncthing folderi, peer-to-peer među prijateljima, metapodaci se prvo uklone. Inspirisano: LocalSend (2022), Magic Wormhole (2016), Syncthing (2013), AirDrop (2011).
- **Biblioteka [1.0]:** polica u Listaju sa OPDS katalozima otvorenih biblioteka na engleskom i srpskom (The Anarchist Library, Project Gutenberg, Standard Ebooks, Wikizvornik, Internet Archive, Projekat Rastko); samo veze, van mreže samo kad licenca dozvoljava. Inspirisano: OPDS (2010), Calibre (2006).
- **Trezor, Košnica, Stanica, režim zina [1.0]:** šifrovani folder sa *Zaključaj i zatamni* (VeraCrypt, 2013; Cryptomator, 2016); razmena preko Bluetooth-a i Wi-Fi Direct-a bez interneta (Briar, 2018; FireChat, 2014); lokalni strim za zajednicu sa tablom (PirateBox, 2011; Icecast, 1999); zin od osam strana u Peru.
- **Skinovi i jedna vizuelizacija po temi [1.0]:** fajl teme može da da skin Gramofonu, Satu, Kalkulatoru, Meraču, Neo DOS-u i traci alata Ormara, i jednu vizuelizaciju (Parne orgulje, Piratski signal, Platinasta loptica…). Inspirisano: Winamp skinovi (1997), Sonique (1998), MilkDrop (2001).
- **Komplet teme za svaku temu [1.0]** (dodato 2. decembra 2026): svaka tema može da nosi skinove programa, jednu vizuelizaciju Gramofona, traku napretka, pokazivače, zvuke, efekte, pozadine, čuvar ekrana, Dijanin kostim i red pri paljenju; kombinuj po želji u biraču; tabela za svih 27 tema. Slogani se ispisuju dok se sistem diže, bez troška vremena. Klasične anarhističke šale (`BAKUNIN`, `MAKHNO`, `KROPOTKIN`, `PROUDHON`, `MALATESTA`, `GOLDMAN`, `ANARCHY`). Koraci 1051 do 1053, [THEME-KIT.sr.md](THEME-KIT.sr.md).
- **Granice:** bez Anarchist Cookbook-a i uputstava za oružje, bez Tor-a ili dark weba kao mogućnosti, ništa što pomaže kršenju zakona; oba izgleda opciona, nikad podrazumevana. Koraci kodiranja 382 do 389, oko 12 čovek-meseci.

**Osternostalgie, istočnoevropski izgled svemirskog doba** (dodato 30. novembra 2026, nizak prioritet; detalji, ton i zasluge u [OSTERNOSTALGIE.sr.md](OSTERNOSTALGIE.sr.md))
- **Osternostalgie [1.0]:** plakatno crvena, krem i kosmički teget, prozori kao bež plastična kućišta sa gedžetima lampicama, pozadine kao dečji svemirski plakati bojicama (*Ka zvezdama!*), Neo DOS u KC režimu, traka napretka *petogodišnjeg plana*, Sputnjik na Satu, čuvari ekrana Planetarijum i Laserski šou, Gramofon kao kasetofon. Inspirisano: VEB Kombinat Robotron (DDR, 1969 do 1990), U880 (Z80 klon, DDR, oko 1980), KC 85 i CAOS (DDR, 1984 do 1988), Sputnjik 1 (SSSR, 1957), projektori planetarijuma Carl Zeiss Jena (od 1923).
- **Drug Robi i Vrhunac 1989 [1.0]:** limeni robot koji odgovara *„Da, druže!”*, Dijana kosmonautkinja, jaja `ROBI`, `PLAN`, `MEGABIT`, `SPUTNIK`. Inspirisano: dečji crteži svemira istočne Evrope (1957 do 1980-ih), megabitni čip U61000 (DDR, 1988).
- **Ton:** retro izgled, ne politička poruka; bez grbova, zastava, partijskih parola ili vođa. Koraci kodiranja 412 do 418, oko 3 čovek-meseca. Bez novih programa.

**Jugonostalgija, jugoslovenski računari i svakodnevica** (dodato 3. decembra 2026, nizak prioritet; detalji, ton i zasluge u [YUGONOSTALGIA.sr.md](YUGONOSTALGIA.sr.md))
- **Jugonostalgija [1.0]:** narandžasta, senf, maslinasta i furnir oraha, prozori kao radio i TV aparati 1980-ih, Neo DOS u režimu Galaksija, pokazivač *gurni da upali*, samoupravna traka napretka, štafeta pri kopiranju, TV kontrolna slika i *Kraj programa*, skin Gramofona sa etiketom ploče. Inspirisano: Galaksija (Voja Antonić, 1983), Lola 8 i TIM-011 (Institut Mihajlo Pupin, 1980-ih), Pecom (Ei Niš, 1985), Orao (1984), Iskra Delta Partner (1983), TV kontrolne slike JRT.
- **Nesvrstani prozor [1.0]:** pravo smeštanje u sredinu (Win+C) uz red *Nesvrstan, i ponosan na to.* Inspirisano: Pokret nesvrstanih (Beograd, 1961).
- **Svi naši jezici napred [1.0]:** srpski (latinica i ćirilica), hrvatski, bosanski, crnogorski, slovenački, makedonski, uz albanski i mađarski, i tastatura za svaki (uz korake 372 do 374).
- **Ton:** topla uspomena, ne politička poruka; bez zastava, petokrake, portreta i ratova 1990-ih. Koraci kodiranja 580 do 586, oko 3 čovek-meseca. Bez novih programa.

**Zvuk i pokret za svaku temu** (dodato 3. decembra 2026, sam kraj roadmapa; detalji u [THEME-SOUND-MOTION.sr.md](THEME-SOUND-MOTION.sr.md))
- **Animacije tema [1.0]:** auto koji se gura, glasanje radničkog saveta i Galaksija palete (Jugonostalgija), prase koje rumeni na ražnju i Kolo (ćirilična tema), Gramofon na 33 i 45 (Roots), zupčanici i para (Mesingana radionica), linije skeniranja i stranice zina (Retrofutura), Platinasta lopta koja skakuće (Neo srebrni), QL palete i Microdrive (ICE Look), po jedan komplet za svaku ostalu temu. Mirno podrazumevano, gasi se sa *Manje pokreta*; Neo meni › Izgled › *Zvuk i pokret*. Inspirisano: Galaksija (1983), Boing Ball (Amiga, 1984), Sinclair QL (1984).
- **Zvuci tema [1.0]:** po jedan komplet zvukova za temu, naši snimci. Prvi deo audio drajvera je urađen (korak 146, HD Audio, `SOUND TEST`); sami kompleti sada nisu u planu. Koraci 600 do 611, oko 7,6 čovek-meseci.

**Video, delatnost današnjice** (dodato 29. novembra 2026; detalji u [CREATIVE-APPS.sr.md](CREATIVE-APPS.sr.md))
- **NeoFilm je podrazumevani video program [1.0]**, sa profesionalnim putem u sebi, ne u novom programu. Jedan video, tri posla: **FFV1** (original bez gubitka za montažu i arhivu), **ProRes ili DNxHR proksiji** (glatko sečenje), **AV1** (objava na vebu i YouTube-u).
- **Montaža preko proksija [1.0]:** proksiji se prave u pozadini za 4K ili na sporim mašinama, sečeš na njima, a izvoz čita originale u punoj rezoluciji; prekidač *Proksi / Original* iznad pregleda.
- **Kodeci odmah po instalaciji [1.0]:** H.264, H.265/HEVC, AV1, VP9, FFV1 i DNxHR čitanje i pisanje, ProRes čitanje (i pisanje kao proksi), preko FFmpeg-a i MLT-a; provera licenci za H.264 i H.265 pre prvog izdanja.
- **Hardversko kodiranje i dekodiranje [1.0]:** Intel Arc B580 sa AV1 kodiranjem (VA-API i oneVPL, `xe` drajver), AMD preko VA-API-ja, NVIDIA NVENC (uz NVIDIA drajver), procesor kao rezerva (SVT-AV1, x264, x265); motor koji radi prikazan je u jednom redu.
- **Konvertuj u… [1.0]:** desni klik na video u Ormaru, Albumu, Pismu ili Kanalu, pa *Veb*, *Mobilni*, *Arhiva*, *YouTube* ili *Za montažu*; radi u pozadini (VideoCraft motor, HandBrake i FFmpeg) na grafičkoj kartici kad može; Smart Drop nudi *Malo za poštu*; `CONVERT` u Neo DOS-u.
- Inspirisano sa: Cinelerra (Heroine Virtual, Linux, 2002) i Cinelerra-GG (Linux, 2010-te), proksi tok rada DaVinci Resolve-a (Blackmagic Design, 2010-te), MovieShop / VLab Motion (Macro System, Amiga, 1995: nelinearna montaža, A/B roll prelazi, Motion-JPEG, slobodan pristup snimljenom materijalu), preseti HandBrake-a (2003).
- Koraci kodiranja 286 do 291, oko 9 čovek-meseci. Bez novih programa.

**U/I za moderni hardver** (dodato 29. novembra 2026; detalji u [ADVANCED.sr.md](ADVANCED.sr.md), X19)
- **Bez suvišne kopije, čekanja ili brave [1.0]:** NVMe sa redom po jezgru i DMA pravo u memoriju programa kroz IOMMU; zahtevi se predaju na deljenim prstenovima na io_uring način, mnogo odjednom; prstenovi bez brava između servisa.
- **Memorija blizu posla [1.0]:** velike stranice za keš fajlova, memorija blizu jezgra koje je koristi (NUMA), framebuffer write-combining (već urađeno, korak 125).
- **Sa diska na grafičku karticu [1.0]:** sa izvornim Xe drajverom NVMe pravo u memoriju Arc B580 kroz Resizable BAR; jedan zajednički keš sličica za Ormar, Album i Sto.
- **Disk [1.0]:** NVMe imenski prostori kao zasebni volumeni, zstd u sloju fajl sistema, čitanje unapred po vrsti fajla.
- Inspirisano sa: Plan 9 (Bell Labs, 1992), BeOS (Be Inc., 1995), io_uring (Linux, 2019).
- Koraci kodiranja 298 do 303, oko 14 čovek-meseci.

**Disk režim, Neo CD plejer** (dodato 29. novembra 2026; detalji u [MUSIC.sr.md](MUSIC.sr.md), M7)
- **Režim Gramofona, ne nov program [1.0]:** ubaciš CD i Gramofon se otvori na **disku koji se vrti** sa odštampanim omotom; omot i imena pesama nađu se sami (MusicBrainz Disc ID, Cover Art Archive, GnuDB, prvo CD-Text), pa se čuvaju offline.
- **Koncertni režim [1.0]:** ceo ekran za televizor i fotelju, projectM ili svetlosna predstava iza omota, tastatura, daljinski ili džojped (kao na CD32 padu); **tekst pesme** preko slike po izboru (lokalni `.lrc` ili LRCLIB), isključen po podrazumevanom; skinovi *Platinum*, *CDTV*, *CD32*, *3DO*.
- **Svira ono što te konzole nikad nisu mogle [1.0]:** FLAC, MP3, Ogg, Opus, AAC, WAV, ALAC i module, slike diska, CD+G, **bez pauza** (gapless) i ReplayGain, **internet radio** (radio-browser.info) i **podkaste** u offline redu vidžeta Vesti.
- **Tvoja muzika sa svih strana (usvojeno 31. decembra 2026, koraci 1530 do 1551, [MUSIC.sr.md](MUSIC.sr.md) M13):** pun stereo umesto 24 kHz mono, FLAC/Ogg/Opus, oznake sa popravljenim starim srpskim kodnim stranama, prava biblioteka, liste koje rade sa stika, ceo red se pamti posle restarta, *stik za kola*, ekvilajzer i alati za audio knjige [1.0]; svoj muzički server (OpenSubsonic, Jellyfin), NAS i UPnP, podkasti usklađeni sa telefonom, besplatna legalna muzika, liste i istorija sa striming servisa kroz njihov izvoz podataka, zvanični striming programi sa Neo mini plejerom i tasterima [1.1]; telefon svira kroz Neo preko AirPlay-a ili Bluetooth-a [1.2]. Nema Spotify-ja ni drugih DRM servisa unutar Neo plejera: ograničenja API-ja i DRM to isključuju.
- **Fizički CD [1.0]:** samo se montira sa imenom albuma na ikoni, `CD0:` u Neo DOS-u, **Izbaci** na ekranu, tasterom, prevlačenjem u Kantu ili `EJECT`; **Snimi u biblioteku** sa paranoia čitanjem i proverom preko AccurateRip-a.
- Inspirisano: 3DO CD Player (The 3DO Company, 1993; detalj proveriti), Amiga CDTV Player (Commodore, 1991), audio CD plejer na Amigi CD32 (Commodore, 1993), Virtual Light Machine (Atari Jaguar CD, Jeff Minter, 1995), Exact Audio Copy (1998) i AccurateRip (2002).
- Koraci kodiranja 310 do 315, oko 6 čovek-meseci. Bez novih programa.

**Vidžet režim, muzički vidžet, medijski tasteri i Sonic Weapon** (dodato 29. novembra 2026; detalji u [WIDGETS.sr.md](WIDGETS.sr.md) i [MUSIC.sr.md](MUSIC.sr.md), M8)
- **Svaki program ima vidžet oblik [1.0]:** ne samo ikonifikacija; umanjiš izvorni ili podržani program i on postaje mali živi vidžet na stolu na koji možeš da klikneš (malo i veliko lice, opisano u manifestu programa i u tool types njegove ikonice); program i njegova pločica su jedna stvar. Inspirisano: BeOS Replicants (Be Inc., 1998), Android vidžeti (Google, 2009), Amiga Workbench tool types (Commodore, 1985).
- **Muzički plejer kao vidžet [1.0]:** Gramofon umanjen je mali plejer kao muzički vidžet na početnom ekranu telefona: omot, naslov, play/pauza, sledeća i prethodna, premotavanje, nasumično i ponavljanje; izgled za svaku temu i skinovi *Džepni*, *Dek*, *Klasik*; jedan vidžet i za svaki MPRIS plejer u Linux kutiji. Inspirisano: Winamp (Nullsoft, 1997), AmigaAMP (Amiga, 1997; proveriti), muzički plejer telefona Marshall London (Marshall, 2016; proveriti).
- **Multimedijalni tasteri [1.0]:** USB HID Consumer Page (jače/tiše, bez zvuka, play/pauza, sledeća, prethodna, nasumično, ponavljanje, izbacivanje) i Bluetooth AVRCP, šalju se plejeru koji je poslednji svirao; softverska verzija kao mini vidžet pored sata ili u Neo meniju; `PLAY`, `NEXT`, `VOLUME` u Neo DOS-u; osnovne **glasovne komande bez mreže** (Pusti, Pauza, Sledeća, Jače, Tiše) tasterom „pritisni i govori”. Moto: *Muzika svuda i uvek.* Inspirisano: Apple Pro Keyboard (Apple, 2000), Amiga tastatura (Commodore, 1985).
- **Sonic Weapon, zvučni sistem [1.0]:** od Sound Blastera 16 do profesionalnih kartica ASIO klase: HDA, AC'97, USB Audio → ALSA → PipeWire; sam nađe karticu i njen najbolji režim (dubina bita, frekvencija, kanali, uključen izlaz), profili *Svakodnevni* i *Studio* biraju se sami, jedna strana Podešavanja › Zvuk, `AUDIO` i `AUDIO:` u Neo DOS-u. Moto: *„Low end sound chip required, best sound given always.”* Inspirisano: Amiga AHI (Martin Blom, 1996), ALSA (Linux, 1998), PipeWire (Linux, 2017).
- Koraci kodiranja 325 do 332, oko 16 čovek-meseci. Bez novih programa.

**Ideje iz Plana 9** (dodato 28. novembra 2026, omaž sistemu Plan 9 from Bell Labs i filmu Eda Vuda *Plan 9 from Outer Space*)
- **„Sve je fajl”** je osnova Neo sistema montiranja: svaki resurs koji program koristi ima ime u njegovom imenskom prostoru.
- **`p9fs`:** interni mrežni prenos fajlova govori 9P2000 (9P2000.L za Linux kutiju): deljeni folderi između NBPOS računara, Linux kutije i virtuelnih mašina, a Zadruga radi kao komanda `cpu` iz Plana 9.
- **Neo Razvodnik** (Plumber): servis koji dobije ime fajla, URL, adresu ili broj telefona i kontekst i odluči koji program to otvara i kako; Datatypes kaže šta je fajl, Razvodnik kaže ko ga otvara.
- **Unija montiranja** (više foldera vidi se kao jedan, za pakete programa i teme) i **imenski prostor po procesu** (svaki program vidi samo ono što mu treba), bezbednosna osnova za Bravu i Dečju sobu.
- Mali omaž: Plan 9 čuvar ekrana sa letećim tanjirima na koncima, `PLAN9` u Neo DOS-u, zasluge u „O programu”. Oko 6 čovek-meseci ([PLAN9.sr.md](PLAN9.sr.md)).

**Monitori i video zidovi** (dodato 28. novembra 2026)
- **Zašto je ovo nedostupno? [1.0]** (1452, vlasnik, 30. decembar 2026): nedostupna opcija piše *nedostupno*, a kad miš stane na nju, Dijana kaže šta fali, sa linkom *Pokaži mi*; Neo DOS `WHY`. Inspirisano: balon pomoć (Apple, System 7, 1991), MUI bubble help (Amiga, 1993).
- **Profili monitora [1.0]:** „Rad”, „Bioskop”, „Prezentacija”, „Igre” čuvaju monitore, rezolucije, Traku i koji program ide na koji monitor; jedan klik za prebacivanje, a profil se ponudi (ne nameće se) kad se monitori utaknu.
- **Video zid [1.0]:** mnogo monitora ili projektora kao jedna slika; kompozitor crta jednu veliku sliku podeljenu po ekranima, sa ispravkom okvira; kasnije i preko više NBPOS računara (Zadruga). **Prikaži na › Projektor** šalje živu kopiju samo jednog prozora. Programi mogu da zamole za monitor preko Neo Kit-a, a korisnikova pravila imaju prednost. Detalji i procene (oko 18 čovek-meseci povrh grafičkih drajvera): [MULTI-MONITOR.sr.md](MULTI-MONITOR.sr.md).

**Arkadna sala, pokretač igara** (dodato 29. novembra 2026; detalji u [GAMES.sr.md](GAMES.sr.md))
- **Sala [1.0]:** prikaz unutar Arkade sa velikim pločicama korica kao kertridži u slotu, kratak nemi isečak kad staneš na igru, police po žanru, platformi, broju igrača i deceniji, brza pretraga dok kucaš, režim za kauč za televizor, prvo džojped; podaci o igrama iz MAME-ovog spiska i libretro baze, bez interneta; attract mode kao čuvar ekrana. Inspirisano: Neo Geo MVS i AES (SNK, 1990), 3DO (The 3DO Company, 1993), Amiga CD32 (Commodore, 1993), EmulationStation (2012), Attract-Mode (2013).
- **Uvek sveži emulatori [1.0]:** MAME i ostali emulatori uzvodno se grade sa Neo zakrpama, testiraju, potpisuju i nude kroz Obnovu; kompleti ROM-ova se proveravaju posle ažuriranja, prethodna verzija ostaje za povratak. Inspirisano: Grunch (MorphOS, oko 2012).
- Koraci kodiranja 292 do 297, oko 8 čovek-meseci. Bez novih programa.

**Atari: snaga za narod** (dodato 29. novembra 2026; detalji u [ATARI.sr.md](ATARI.sr.md))
- **Izgledi su već planirani:** GEM Look, MiNT Look i Štamparski sto (iznad, koraci 322 do 324).
- **GEM pogodnosti [1.0]:** živ ikonizovan prozor, *Pokreni sa parametrima* za svaki program komandne linije (TTP način), funkcijski taster po programu, maska fajlova po prozoru Ormara Pro. Inspirisano: `.TTP` programi (TOS, 1985), *Install application* (TOS površina), ikonizacija u MultiTOS-u (1993).
- **Otvoreni drag and drop i razgovor programa [1.0]:** javan protokol u kome se primalac i pošiljalac dogovore o najboljoj vrsti podataka, uz poruke površine kao *otvori ovo* i *ovaj fajl se promenio*. Inspirisano: GEM drag and drop protokol (Atari, 1993), AV protokol (Gemini površina, rane 1990-te; treba proveriti).
- **Atari kutija u Arkadi [1.0]:** Hatari sa slobodnim EmuTOS-om podrazumevano (zaštićeni ROM nije potreban), ST/STE/TT/Falcon, FreeMiNT + XaAES na ARAnyM-u, Atari konzole kroz RetroArch i MAME. Inspirisano: Hatari (2001 do danas), EmuTOS (2001 do danas).
- **Režim Strana u Peru i Štamparska soba [1.0]:** okviri, povezan tekst, matrične strane, maske, pregled separacija, PDF/X-4 i rasterizovanje za jeftine štampače. Pero raste, nema novog programa. Inspirisano: Calamus (DMC, Atari ST, 1987; invers Software, 1997 do 2017).
- **MIDI od prvog minuta [1.0]:** uključi USB MIDI klavijaturu i svira, sa General MIDI sintisajzerom kao rezervom i MIDI clock-om između programa. Inspirisano: ugrađeni MIDI priključci Atari ST-a (1985), Cubase (Steinberg, ST, 1989), Notator (C-Lab, ST, 1988).
- Koraci kodiranja 345 do 350, oko 17 čovek-meseci. Nema novih programa.

**Drugi Amiga putevi: p.OS, Amithlon, Amiga Anywhere** (dodato 29. novembra 2026; detalji u [MORPHOS.sr.md](MORPHOS.sr.md))
- **Pospremanje posle programa [1.0]:** kad se program završi ili sruši, NBPOS vraća i njegove ikone na Traci, pločice, portove, assign-ove i tajmere, a Domar kaže šta je pospremljeno. Inspirisano: praćenje resursa u p.OS-u (proDAD, Amiga, 1996; treba proveriti).
- **Klasična sesija iz menija za pokretanje [1.0]:** izaberi sačuvanu Arkadnu kutiju (Amiga 1200, Atari Falcon) u meniju za pokretanje i NBPOS se pokrene pravo u nju preko celog ekrana, kao zaseban računar. Inspirisano: Amithlon (Harald Frank i Bernie Meyer, x86 PC, 2001).
- **Neo Anywhere programi [1.0]:** mali programi kao WebAssembly, jedan fajl za x86_64 i ARM, jednom prevedeni u izvorni kod pri instalaciji, svaki u svom pesku. Inspirisano: Tao Group VP i intent (1998), Amiga Anywhere (Amiga Inc., 2001; treba proveriti).
- Koraci kodiranja 351 do 354, oko 12 čovek-meseci.
**Neo igre koriste ceo sistem** (dodato 23. decembra 2026, verzija 1.3; detalji u [GAMES-OS.sr.md](GAMES-OS.sr.md))
- **Igra je građanin sistema [1.0]:** veze se prave jednom u `neo-game.library`, pa ih svaka Neo igra dobija: profil sistema za igru (osvežavanje, profil procesora, zvuk za igre, *Ne uznemiravaj*), svoj ekran koji se povlači na Amiga način, zamrzavanje, sejv bilo gde i premotavanje uz sejvove koje čuva DeLorean, Lux port po igri za skripte i modove, sadržaj igre kao datatype-ovi uz Smart Drop, Dijanini saveti i Mozak koji nikad ne igra umesto tebe, vidžeti (dnevna zagonetka, *Ti si na potezu*), tvoja muzika kroz Gramofon, mapa na drugom monitoru, LAN i igra na daljinu bez naloga, kartice dozvole po igri i ograničenje vremena za decu, izgled i jezik sistema u igri, *Kako je ovo napravljeno?*, medalje bez mreže, oznaka *Neo native*.
- **Pravilo poštenih igara:** bez reklama, bez loot box-ova, bez plaćenih dodataka, bez praćenja u bilo kojoj igri na Neo polici.
- Inspirisano: Amiga ekrani (AmigaOS 1.0, 1985), ARexx (Amiga, 1987), AmigaOS datatypes (AmigaOS 3.0, 1992), Feral GameMode (Linux, 2018), Action Replay (Datel, Amiga, 1989, treba proveriti), Nintendo DS (2004), Steam Remote Play Together (Valve, 2019), QBasic Gorillas (MS-DOS 5, 1991).
- Koraci kodiranja 1143 do 1158, oko 16 čovek-meseci (1.3, tema 4).

**Polica strategija i igre koje traže tvoje fajlove** (dodato 30. novembra 2026; detalji u [GAMES.sr.md](GAMES.sr.md))
- **Slobodne strateške igre [1.0]:** Freeciv, OpenTTD (sa slobodnim kompletima OpenGFX/OpenSFX/OpenMSX), UFO: Alien Invasion (potpuno slobodna igra u stilu X-COM-a), FreeOrion, Widelands, Warzone 2100 i Hedgewars pridružuju se igrama 0 A.D. i Wesnoth kao gotove igre preko Flatpaka.
- **OpenXcom kao „Branioci” [1.0]:** isporučuje se GPL-3.0 motor; originalni X-COM podaci nisu slobodni, pa ih korisnik donosi iz svoje kopije (Steam, GOG ili CD). Neo nikad ne isporučuje zaštićene fajlove igara.
- **„Ova igra traži tvoje fajlove” [1.0]:** jedna strana u Arkadi za OpenXcom, OpenApoc, Pyskool, ROM-ove i BIOS fajlove: nađi ih na ovom računaru, izaberi folder ili CD/ISO, provera imena i kontrolnih suma, kopija u `DOCS:Games/`, ponovna provera posle ažuriranja kroz Obnovu. Inspirisano: folder sa podacima u OpenXcom-u (od 2010), provera ROM-ova u MAME-u (od 1997), OpenRA instalacija sadržaja (od 2010).
- *Korak 565, paket muzike izdavača, otpao je 30. decembra 2026 (vlasnik): muzika igara je naša ili vlasnikova.*
- Koraci kodiranja 560 do 565, oko 5 čovek-meseci. **Verzija 1.1:** domaći Neo portovi ovih igara kroz SDL na Neo Kitu, koraci 566 do 571, oko 24 čovek-meseca.

**Grafika, stariji računari i fajl sistemi** (dodato 29. novembra 2026; detalji u [GRAPHICS.sr.md](GRAPHICS.sr.md), [FILESYSTEM.sr.md](FILESYSTEM.sr.md), [INSTALLER.sr.md](INSTALLER.sr.md))
- **Neo RTG [1.0]:** jedan grafički sloj iznad svake kartice: zapis mogućnosti za svaku karticu i monitor (Vulkan osobine, EDID, GOP režimi), jedan API (Vulkan 1.4, OpenGL kroz Zink, Direct3D kroz DXVK u Linux kutiji), lak nativni drajver za prikaz koji počinje od Intel Xe izlaza na Arc B580. Rezervne rezolucije 800 x 600, 1024 x 768 i 1920 x 1080; nativna rezolucija na najvišem zajedničkom osvežavanju (Productivity); profili Efficient, Pro i HDR zasive ono što kartica ili monitor ne mogu, sa razlogom; dubina boje 8/16/24/30 bita kao Amigini bitplanovi. *Prilagođava se mogućnostima kartice i uvek daje najbolju, najsvetliju i najoštriju sliku.* Inspirisano: CyberGraphX (AmigaOS, 1995), Picasso96 (AmigaOS, 1996), ECS Productivity režim (Amiga, 1990) i AGA čipset sa DblPAL-om (Amiga, 1992), BeOS grafički dodaci (BeOS, od 1995).
- **Neo for Retro PC [1.0]:** profili procesora za rane x86_64 (Athlon 64, Opteron, Pentium 4 sa EM64T), Core 2 i starije ARM ploče (Raspberry Pi 3 i 4, Allwinner H5 i H6, Rockchip RK3399, netestirano); minimum x86_64 ili ARMv8-A, grafika OpenGL 2.1 ili softversko crtanje; put OpenGL 2.1 za Intel GMA, Radeon X1000 i GeForce 6/7. Cyrix 6x86MX/MII, Pentium III i 32-bitni Pentium 4 ne mogu da pokrenu 64-bitni kernel; izdanje *Neo Retro i686* je samo ideja. Inspirisano: Amithlon (AmigaOS na x86 računarima, 2002).
- **Nativni Neo fajl sistem [1.0]:** bez swapa (umesto toga sažeta memorija i rano upozorenje), copy-on-write sa ekstentima pa je fragmentacija mala, žurnal i kontrolni zbirovi sami od sebe, indeks B+ stabla za brzu pretragu, **dinamički keš diska** koji pročita keš i brzinu diska i sporijem disku pomogne iz RAM-a, zaštićen sistemski volumen samo za čitanje (A i B) dok sistem ne ode u ROM, i korisnički volumen (`ENV:`, dokumenti) iznad svake sistemske komponente pri ažuriranju. Inspirisano: BeOS BFS (BeOS, 1997), ZFS (Solaris, 2005), Plan 9 (Bell Labs, 1992).
- **Svaki disk koji imaš [1.0]:** čitanje i pisanje FAT32, exFAT, ext3/4, NTFS; čitanje btrfs, ISO 9660 i UDF; Amiga OFS/FFS i SFS čitanje i pisanje, PFS3 čitanje. Novi fajl sistem je jedan modul (hendler), bez ponovnog prevođenja kernela. Instaler traži jednu slobodnu particiju ili pametnu promenu veličine na kraju diska; Neo particija u Windowsu ne dobija slovo, a Linux je ne montira. Inspirisano: AmigaOS FileSystem hendleri (AmigaOS, 1985).
- Koraci kodiranja 333 do 344, oko 58 čovek-meseci (grafika 20, Retro PC 4, fajl sistemi 34).

**Vremeplov, rezervne kopije i vraćanje** (dodato 29. novembra 2026; detalji u [BACKUP.sr.md](BACKUP.sr.md))
- **Vremeplov [1.0]** je program za rezervne kopije (ranije ime Čuvar), nacrtan kao naš retro-futuristički auto koji vozi napred dok pravi kopiju i pretvara se u viktorijansku vremensku mašinu (po romanu H. Dž. Velsa *Vremenska mašina*, 1895) koja putuje nazad dok vraća. U planu se do 29. novembra 2026. zvao DeLorean; to ime se ne koristi (zaštićen znak), a *Time Machine* je Appleov (2007), pa je naveden samo kao inspiracija. Oba nova imena treba proveriti pre 1.0. Čuva samo ono što je tvoje: podešavanja `ENV:`/`ENVARC:`, `DOCS:`, dokumente i raspored Stola, `TEMP:` ako štikliraš, i spisak instaliranih programa; nikad sistem, koji je potpisan sloj samo za čitanje.
- **Jedan fajl** (`.timetrip`, tar i zstd) koji svaki sistem može da otvori, sa manifestom, datumom, malom slikom Stola, kontrolnim zbirovima i izbornim PAR2 i lozinkom; deli se ispod 4 GB za FAT32 ključeve; na USB, CD/DVD/Blu-ray, `SMB:`/`SSH:`/`NAS:` ili folder; *Samo ono što se promenilo* posle prve pune kopije; provera posle upisa.
- **Vraćanje bez velike pompe:** otvori fajl, vidi datum i **pregled** kako bi stanje trebalo da izgleda (slika Stola iz kopije pored današnje i spisak promena), potvrdi **dva puta** (druga potvrda imenuje datum), a **povratna karta** jednim klikom poništava vraćanje. I pojedinačni fajlovi i podešavanja jednog programa; Instaler posle nove instalacije nudi Vremeplov fajl, a stara podešavanja se pri nadogradnji prevode po svojim `ENV:` verzijama.
- **Vremeplov Spas**, odvojen i samo za hitne slučajeve: slika particije i kopija GPT-a iz menija za pokretanje ili sa USB ključa kad sistem ne može da se pokrene, u crvenom okviru sa dvostrukom potvrdom.
- **Prva pomoć [1.0]** (koraci 504 do 507): potpisan slot od 256 MB sa Neo DOS-om i automatskom lestvicom obnove posle tri neuspela starta (podešavanja iz poslednjeg uspešnog starta, bezbedan start, prethodni A/B sistem, obnova iz ISO-a, mreža), svaki korak i ručno; slika particije iznad i lokalna kopija ISO-a samo uz objašnjenje i pristanak na zauzeće prostora ([RECOVERY.sr.md](RECOVERY.sr.md)).
- **Intelligent Crunch [1.0]** (koraci 508, 509 i 1054 do 1058): `crunch.library` sa potpisanim podbibliotekama (zstd, LZ4, LZMA2 + BCJ za programe, FLAC, JPEG XL bez gubitka, Brotli, Shrinkler), transparentno u Neo FS-u i korisničko Crunchuj samo gde se isplati; čita stare Amiga crunchovane fajlove ([CRUNCH.sr.md](CRUNCH.sr.md)). Inspired by: XPK (Amiga, rane 90-e), Turbo Imploder i PowerPacker (Amiga, kraj 80-ih), Stacker i DoubleSpace (MS-DOS, 1990. i 1993.), zstd u Btrfs-u (Linux, 2017).
- Inspirisano sa: Amiga Backup Version 3 (AmigaOS 3.2, 2020-e), BackUp (Onyxsoft, AmigaOS 2.04, 1990-e), AMI-Back i Diavolo Backup (Amiga, 1990-e), DiskPart i Amiga Guardian (Amiga, 2020-e), Video Backup System (Amiga, 1990-e), Time Machine (macOS 10.5, 2007); tačne godine za proveru ([BACKUP.sr.md](BACKUP.sr.md)).
- Koraci kodiranja 361 do 365, oko 10 čovek-meseci. Bez novih programa: Čuvar raste u Vremeplov.

**Pomoć, tutorijal i „Ako prelazite sa…”** (dodato 29. novembra 2026; detalji u [HELP.sr.md](HELP.sr.md))
- **Pomoć i pretraga na nivou celog OS-a [1.0]:** jedno polje nalazi strane pomoći, stavke menija, strane Podešavanja, programe, Neo DOS komande i fajlove, grupisano kao *Uradi*, *Nauči*, *Pogledaj*, *Otvori*; reči iz drugih sistema (*Control Panel*, *Finder*, *Workbench*) vode do Neo imena; „Pokaži mi” pokazuje pravo dugme.
- **Tutorijal pri prvom paljenju [1.0]:** interaktivan, može da se preskoči, sa folderom za vežbu; ponovo u svakom trenutku iz Pomoći i Podešavanja.
- **Ako prelazite sa… [1.0]:** Windows, macOS, Linux, AmigaOS/MorphOS/AROS, Sinclair QL, ZX Spectrum i Commodore, konzole i retki 8- do 32-bitni računari: šta je isto, šta je drugačije, gde su stvari sada, sa tabelama tastera i odgovarajućim promo videima.
- **Deo OS-a:** pomoć se ažurira sa svakim ažuriranjem preko Obnove kao paket pomoći i pregleda se na svakom izdanju, na oba jezika.
- Inspirisano sa: AmigaGuide (Commodore, AmigaOS, 1992), oznake Apple Guide-a (System 7.5, 1994), Apple Help Viewer (Mac OS 8.5, 1998), pretraga u meniju Help (Mac OS X 10.5, 2007), BeOS User's Guide (Be Inc., kraj 1990-ih; za proveru).
- Koraci kodiranja 366 do 369, oko 12 čovek-meseci. Bez novih programa: raste program Pomoć.

**Pokazivač (kursor)** (dodato 29. novembra 2026; detalji u [THEMES.sr.md](THEMES.sr.md))
- **Uvek vidljiv [1.0]:** podrazumevani pokazivač je **beo sa crnom ivicom**, čitljiv na svakoj pozadini; varijanta za pristupačnost je **crna sa belom ivicom**.
- **Tri veličine [1.0]:** 1x, 2x i 3x, oštar u svakoj veličini (crta se kao vektor, ne razvlači se); veliki profil počinje od 2x; izborno *protresi da nađeš* ga na trenutak uveća.
- **Svaka tema ima svoj pokazivač [1.0]:** izgledi Workbench, ICE, Spectrum, GEOS i Prvi Sto donose svoj pokazivač u fajlu teme; mali uređivač pokazivača u Podešavanjima, po uzoru na Amiga Preferences.
- Inspirisano sa: Amigin uređivač pokazivača u Preferences (Workbench 1.0, 1985; sprajt širok 16 piksela u tri boje plus providna; „PointerX”, kako je navedeno u zahtevu, za proveru), veličina kursora u Mac OS X (Universal Access, Mac OS X 10.4, 2005) i protresi da nađeš (OS X 10.11, 2015).
- Koraci kodiranja 370 i 371, oko 2 čovek-meseca.

**Dva jezika i srpska ćirilica** (dodato 29. novembra 2026)
- **Brza promena jezika [1.0]:** stavka jezika pored sata na Traci i u sistemskom meniju; prvo paljenje nudi **engleski** ili **srpski (latinica)**, ćirilica je još jedan izbor.
- **Dvojezični Neo DOS [1.0]:** poruke i `HELP` na srpskom ili engleskom, komande ostaju iste reči na oba.
- **Realan redosled:** za 1.0 izbor pri prvom paljenju, brza promena za novootvorene prozore i dvojezični Neo DOS; **promena uživo u svakom otvorenom prozoru** (gore) je cilj za verziju 1.2, u planu (vlasnik, 10. decembar 2026). **Srpski ćirilični raspored tastature** i provereni ćirilični fontovi su u planu i nisu bloker za 1.0.
- Koraci kodiranja 372 do 374, oko 5 čovek-meseci.

**Ideje od moderne konkurencije** (dodato 29. novembra 2026; istraživanje, izvori i krediti u [MODERN-OS.sr.md](MODERN-OS.sr.md))
- **Prozor u moj Neo [1.0]:** tvoj sopstveni sto u bilo kom pregledaču (kod za uparivanje, prvo kućna mreža, nikad oblak neke firme); **Neo u kartici**, živi demo sto za README. Inspirisano: Friend OS (Friend Software Labs, 2014/2017), FlowOS (veb desktop, 2020-te), noVNC (2010).
- **Kućni server [1.0]:** režim Podešavanja i Ormara: preslikani diskovi, deljenja `NAS:`, Jellyfin, kopije cele kuće (Vremeplov), **Kopija kod druga** na NBPOS prijatelja, nikad onlajn nalog. Inspirisano: HexOS (Eshtek, 2024), TrueNAS SCALE (2022), CrashPlan (Code42, 2007).
- **Gosti [1.0]:** slobodni sistemi (Haiku, AROS, FreeDOS, Plan 9, Redox, ReactOS, jedan BSD) na jedan klik u Linux kutiji, `GOST:` preko 9P-a, `GUEST` u Neo DOS-u. Inspirisano: AnyVM (anyvm-org, 2020-te), GNOME Boxes (2011).
- **Čuvar sistema, zamena bez restarta, Neo recept [1.0]:** pali drajveri se sami vraćaju; Neo servisi se ažuriraju bez restarta; cela tvoja postavka kao jedan čitljiv fajl recepta. Inspirisano: MINIX 3 (2005), Redox OS (2015), Theseus OS (OSDI 2020), NixOS (2003/2006).
- **Boje poverenja i kartica dozvola [1.0]:** boja u naslovnoj liniji koju nijedan program ne može da prefarba kaže odakle program dolazi; pre prvog pokretanja Brava pokaže njegova prava u četiri obična reda. Inspirisano: Qubes OS (2012), Fuchsia (Google, od 2016), Android dozvole u radu (2015).
- **Živi titlovi, pristup prekidačem, pokazivač glavom [1.0]:** sve na uređaju, bez oblaka. Inspirisano: Android Live Caption (2019), Android Switch Access (2014), macOS Head Pointer (2019), Project Gameface (Google, 2023).
- Koraci kodiranja 355 do 360, oko 11,5 čovek-meseci. Novi režimi, bez novih programa.

**Pametni principi iz Sculpt OS-a** (dodato 16. decembra 2026; vlasnik je pitao 12. decembra koje principe Sculpt OS-a, Genode sistema na koji Tvrđava prelazi, možemo da primenimo; detalji, zasluge i srpski aspekt u [SCULPT.sr.md](SCULPT.sr.md), S1 do S7)
- **Mapa sistema u Domaru [lite]:** živ crtež svih drajvera, servisa i programa i ko koga koristi (disk, mreža, mikrofon, kamera); *Pogled unutra* pokazuje podešavanja i stanje svakog dela čitljivim tekstom, izmena važi odmah; izgled *Dispečerska tabla* po JŽ dispečerskim tablama. Start meni › Sistem › Mapa sistema, Domar *Prikaz › Mapa sistema*, `SYSMAP`. Inspirisano: Sculpt OS graf komponenti i Leitzentrale (Genode Labs, 2018), Sculpt OS 26.04 (2026).
- **Daj samo ovo [lite]:** kartica dozvola (359) postaje ruta: program vidi samo izabranu fasciklu, mrežu ili kameru; ostavu čita samo program u fokusu kad ti nalepiš; snimak ekrana uz tvoj izbor. Brava, *Program › Šta ovaj program vidi…*, `ROUTE`. Inspirisano: Genode rutiranje sposobnosti (2008), Sculpt (2018).
- **Budžet po programu [lite]:** memorija i udeo procesora po programu u Domaru (*Kućni budžet*); program koji preraste budžet staje sam, a miš i Traka nikad ne zamrznu. Domar *Program › Budžet…*, `BUDGET`. Inspirisano: Genode kvote memorije (2008).
- **Kontrolna tabla [lite]:** Domar preko celog ekrana, crta ga sistem, radi i kad se Sto zaglavi; Win+Shift+Esc (usvojeno 16. decembra 2026), Neo meni › Kontrolna tabla, Domar *Prikaz › Preko celog ekrana*. Inspirisano: Sculpt Leitzentrale na F12 (2017).
- **Čist start i Šta sam promenio [lite]:** start sa fabričkim podešavanjima bez brisanja tvojih (meni za start, korak 757); strana Podešavanja sa svakom razlikom od fabričkog i *Vrati ovo*; `CHANGES`. Inspirisano: Sculpt osnova bez stanja (2018), Amiga *No Startup-Sequence* (1990).
- **Izdavači i verzije u Riznici [lite]:** ko je izdao program i njegov potpis, novi izdavač samo ključem, *Program › Verzije…* i *Koristi prethodnu verziju* za jedan program. Inspirisano: Genode depo (Genode 17.05, 2017).
- U 1.1: **Neo pravi Neo**, Application SDK na samom Neou, `BUILD`, `RUN`, `TEST` (korak 785). Inspirisano: Goa SDK na Sculpt OS-u (2026).
- Koraci kodiranja 779 do 784 (1.0, oko 9 čovek-meseci) i 785 (1.1, oko 3 čovek-meseca). Samo dokumentacija, ništa nije kodirano.

**Traka napretka prati temu** (dodato 2. decembra 2026; detalji i krediti u [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), PB1 do PB7)
- **Traka napretka sa temama [1.0]:** Neo Kit traka napretka uzima podlogu, punjenje, okvir, oblik i stil iz fajla teme, sa stilom za svaki izgled (blokovi u Sivoj kancelariji, odsjaj koji putuje u Staklu, pruge učitavanja u Spectrumu...). Danas traku ima samo prozor *Zdravo*, stalnu narandžastu. Inspirisano sa: MUI podešavanja (Amiga, 1993), MUI 4 prelivi u punoj boji i oblici kontrola po izboru korisnika (MorphOS, MUI 4 alfa 2005), Mac OS 8 Platinum (Apple, 1997), Windows NT 4.0/2000 (Microsoft, 1996/2000), Windows Vista/7 (Microsoft, 2007/2009).
- **Vaša traka [1.0]:** „kao tema” ili bilo koji stil, boja, debljina i tekst, čuva se u `ENV:`; mirna traka sa rečima uz *Manje pokreta*; napredak na dugmetu programa na Traci i u Neo DOS-u; stanar (Dijana ili drugi) dodaje traci svoj detalj. Inspirisano sa: napredak na traci zadataka u Windows 7 (Microsoft, 2009), Unity launcher (Canonical, 2010).
- Koraci kodiranja 436 i 437, oko 1 čovek-mesec.

**Liste uzora**
- AmigaOS, Atari TOS i FreeMiNT, klasični Mac, BeOS i Haiku, RISC OS, Plan 9 from Bell Labs, ZX Spectrum, te navike modernog macOS-a i Unix sveta: vidi strane plana ispod.

### Izgled Korenje i kutak Legalizuj 18+ (dodato 30. novembra 2026)

- **Izgled Korenje** (opcioni, nikad podrazumevan): crvena, zlatna i zelena pruga na vinil crnoj, pesku i palminom drvetu; ikone kao sanduk ploča; tri pozadine *Korenje i vinil*; izgled gramofona za Gramofon; Dijana sa naočarima i pletenom kapom; Neo DOS egg-ovi `ONELOVE`, `ROOTS`, `DUB`, `SKANK`, `IRIE`; čuvar ekrana *Dub talasi*. Inspirisano: rastafarijanska crvena, zlatna i zelena (Jamajka, od 1930-ih), sound system kultura (Jamajka, od 1950-ih), `fortune` (Unix, 1979).
- **Zvuci Korenja i kutak Legalizuj 18+** (promenjeno 30. decembra 2026): naši i vlasnikovi zvuci kao zvučni font Korenja; egg `LEGALIZE` sa linkom ka kompilaciji *Legalizuj 2026*, oznaka 18+, samo nalozi odraslih, isključen dok se ne uključi.
- Kodirano 3. decembra 2026 (koraci 382 do 384): tri pozadine *Korenje*, *Vinil* i *Sound system* (Neo meni › Pozadina), Roots ikone u Neo meniju, pločica **Gramofon** sa pločom koja se vrti i ručicom (Neo meni › Gramofon, u svakom izgledu), Dijana Korenje koja klima u ritmu i prazno mesto za gosta. Još bez zvuka (nema audio drajvera). Posle vlasnikovog testa: Gramofon ostaje u svakom izgledu, a svaka pločica na desktopu se pomera za traku sa naslovom.
- Koraci kodiranja 382 do 388, oko 7 čovek-meseci ([RASTA-THEME.sr.md](RASTA-THEME.sr.md)).

### Mreža, Bluetooth, HDR, štampa, fontovi, Wayland i najnoviji čipovi (dodato 10. decembra 2026)

- **Žičana mreža i Wi-Fi [1.0]:** Ethernet (Intel I21x/I22x, Realtek RTL8111/8125) i Wi-Fi (Intel, MediaTek, Realtek; WPA2 i WPA3), prvo x86_64, Pi 5 kasnije (drajveri: korak 625); **kutak za Wi-Fi** (korak 626) na Traci i u Podešavanja › Mreža, Neo DOS `NET` i `WIFI`. *Inspirisano: AmiTCP (Amiga, 1994), iwd (Intel, Linux, 2018), Mac OS AirPort meni (Apple, 1999).*
- **Pun Bluetooth [1.0]:** adapteri koji se već nalaze počinju da rade: tastature, miševi, gejmpedovi, slušalice (A2DP, HFP), medijski tasteri, slanje fajlova; Podešavanja › Bluetooth i ikona na Traci. *Inspirisano: BlueZ (Linux, 2001), Mac OS X Bluetooth Setup Assistant (Apple, 2002).*
- **HDR [1.0]:** HDR profil Neo RTG-a na HDR10 i HLG monitorima, radni sto preslikan u HDR na nivou bele koji izabereš, Podešavanja › Ekran › HDR. *Inspirisano: Windows HDR (2017), KDE Plasma HDR (2024), macOS EDR (Apple, 2019).*
- **PCL štampa [1.0]:** laserski štampači koji ne govore IPP Everywhere dobijaju PCL 5 i PCL 6 preko USB-a ili mreže, kao `PRT:` ikona. *Inspirisano: HP PCL (Hewlett-Packard, 1984), Amiga `DEVS:printers` (1985), CUPS (1999).*
- **Osnovni fontovi [1.0]:** DejaVu i Liberation (metrički jednaki Arial, Times New Roman, Courier New), sa srpskom ćirilicom i latinicom i srpskim kurzivnim б, г, д, п, т; Podešavanja › Fontovi. *Inspirisano: DejaVu (2004), Liberation (Red Hat, 2007), Amiga `FONTS:` (1985).*
- **Wayland u Linux kutiji [1.0]:** Linux programi kao Neo prozori kroz Wayland, Xwayland za starije X11 programe. *Inspirisano: Wayland (Linux, 2008), Xwayland (2014).*
- **Podešeno za najnovije čipove [1.0]:** profili po čipu za najnovije Intel i AMD procesore (x86-64 v2/v3/v4, AVX-512, AVX10, AMX tek posle CPUID provere) i Neo RTG profili za najnovije grafičke kartice (prvo Arc B580). *Inspirisano: x86-64 nivoi mikroarhitekture (2020), CachyOS (2021), Picasso96 (Amiga, 1996).*
- Koraci kodiranja 626 do 634, oko 17 čovek-meseci ([ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md)).


### Dodaci vlasnika od 3. decembra 2026 i funkcije koje nisu imale korak (dodato 23. decembra 2026)

Iz [ADDITIONS-REVIEW.sr.md](ADDITIONS-REVIEW.sr.md) i [ADDITIONS-MAPPING.sr.md](ADDITIONS-MAPPING.sr.md). Detalji i procene: [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), koraci 572 do 581, 439 i 1001 do 1065.

- **Centrala tema [1.0]** (korak 439): detaljna podešavanja svakog izgleda, sa malim uređivačem tema, uređivačem ikona i pikselskim uređivačem.
- **Izgled po programu [1.0]** (573): gedžeti, fontovi, boje i okviri svakog programa po tvom izboru u Centrali tema, čuvaju se u `ENVARC:`. Inspirisano MUI podešavanjima po programu (Stefan Stuntz, Amiga, 1993).
- **Tačkasti izgled i svetlosna traka [1.0]** (574): tačkasti font, jednobojni vidžeti, jedan crveni akcenat, tanka traka na Traci za obaveštenja i napredak (LED tastature po želji). Inspirisano Nothing Phone (1) Glyph Interface (Nothing, 2022).
- **Uskršnje jaje `VOODOO` [1.0]** (575): nacrtan *Neo 3D* uvodni ekran u Neo DOS-u, *SLI: dve Dijane crtaju svaki drugi red*; bez 3dfx grafike. Inspirisano 3dfx Voodoo uvodnim ekranom (PC, 1996).
- **Slogan dana [1.0]** (576): jedna Neova rečenica u O sistemu, pri paljenju i u čuvaru ekrana. Inspirisano reklamama za računare iz 1980-ih.
- **Dan bez mreže i Papir izgled [1.0]** (577): jedan prekidač ili raspored gasi mrežu, obaveštenja i vesti; alarmi i pozivi omiljenih ostaju; miran izgled pogodan za E Ink. Inspirisano Mudita Pure (2021).
- **Kalendar sa zumom vremena [1.0]** (578): jedna vremenska linija od sata do godine. Inspirisano BALMUDA Phone Scheduler (2021).
- **Strana Energija u Meraču [1.0]** (579): potrošnja struje, baterija ili UPS, profil *Eko*. Inspirisano Puma Phone (2010).
- **Warp3D i MiniGL u Amiga sloju [1.0]** (580): Amiga 3D pozivi prevedeni na OpenGL i Vulkan. Inspirisano Warp3D (Haage & Partner, 1998).
- **Neo svuda (Neo Everywhere) [1.0, ARM netestiran]** (581): profil za jeftine ARM ploče sa paketom znanja van mreže, nadogradnjama sa USB stika, štednjom podataka i jezičkim paketima. Inspirisano OLPC XO (2007), Kiwix (2007).
- **Više monitora i video zidovi [1.0]** (1001, 1002); **AmigaOS skup funkcija** (1003 do 1011: AROS API sloj, Shell, Zune, Wanderer, Directory Opus 5, Galileo, Scalos, FS-UAE, Janus-UAE); **Klasični Mac** (1012 do 1014); **`.info` ikone** (1015) i **animacije diskova** (1016) na kraju 1.0; **Chronos** snimci (1017); **Otvoreni prevodilac desnim klikom** (1018); **paket klasičnih igara i Kristal** (1019); jaje „milioneri” (1020, tekst čeka vlasnika).
- **Više monitora [1.0]:** jedan neprekidan sto preko svih monitora (prozori prirodno nastavljaju preko ivice u pravoj veličini, i kad su rezolucije različite); svaki prozor pamti svoj monitor po identitetu monitora i vraća se na njega kad se monitor ponovo utakne; desni klik na naslovnu traku za **Pomeri na › Monitor 2**, ili Neo + Shift + strelica; pravila „uvek otvaraj ovde” po programu; jedna Traka ili Traka na svakom monitoru.
- **1.1:** profili korisnika dečji, običan i pro (1021), profil Dečja soba (1022), Language, Application i Theme SDK (1023 do 1025), pun nativni office nad LibreOfficeKit-om (1026), Pro izdanja na ArtCraft-u (1027), most ka školskom serveru (1028).
- **1.2:** promena jezika uživo (1029), Neo Studio, Cut i Broadcast (1030), Neo Oživi (1031), NT kutija sa ReactOS-om i LiberNT-om (1032, 1451), NBPOS na telefonima (1033), izvoz za Android i iOS (1034), Gecko i Chromium u Putniku (1035), stavka za Steam (1036), lični adapter za Neo asistenta (1037).
- **1.3 i kasnije:** Sputnik 89 kao naša igra u stilu Warblade-a (931; licencirani Warblade Neo, 1038, otpada); Neo Retro i686 ostaje ideja (1039).
- **Novi brojevi, ništa drugo se ne menja:** Retrofutura je sada 1040 do 1047, Neo ASIO 1048 do 1050, komplet teme 1051 do 1053, Intelligent Crunch 508, 509 i 1054 do 1058. Sledeći slobodan korak: 1344 (1324 do 1326: pravi FilmCraft i PhotoCraft sa Neo GUI-jem u 1.3; 1066 do 1323 su zauzeli druge strane i PR-ovi; 1327 do 1342 su koraci nađeni u docs-u koji nisu imali broj, 24. decembar 2026: Neo BOOPSI i biblioteke 1327 do 1329, zaključne runde pomoći 1330 do 1333, `U:` 1334, dozvola za slike ekrana 1335, standardni deo SysInfo-a 1336, predlozi 1337 do 1342; 1343 diskovi u okviru zakona).
- **Iz BeOS-a i RISC OS-a [1.0]** (1059 do 1065): atributi i žive pretrage u Ormaru (1059), medijski graf za audio server (1060), tipovi fajlova sa omiljenim programom (1061), sve 1.0; vektorske ikone (1062), pošta kao pretrage u Pismu (1063), program kao fascikla (1064), sve 1.1; RISC OS u Arkadi preko RPCEmu-a (1065), 1.2. Inspirisano BFS-om i Tracker-om (BeOS, 1997), Media Kit-om (BeOS R4, 1998), HVIF-om (Haiku, 2006) i RISC OS `!App` fasciklama (Acorn, 1988).

## 3b. Prebačeno iz Pro u plan za obične računare (27. novembar 2026)

Sve što ne čeka potpuni hardver sada je u planu (1.0, osim gde piše kasnija verzija). Gde je Pro tekst tražio namenski hardver, NBPOS koristi softversku verziju.

| Pro ideja | U NBPOS-u |
| --- | --- |
| Sve igre ([GAMES.sr.md](GAMES.sr.md)) | Softverske verzije; Sputnik 89 je naša igra u stilu Warblade-a |
| Arkada | Emulatori: MAME, DOSBox, ScummVM, RetroArch, FS-UAE, Classic Mac; plus igre otvorenog koda preko Flatpaka |
| Paket Radionica (video, foto, crtanje) | NeoFilm (Kdenlive), NeoPhoto (GIMP i Inkscape), Album (gThumb) |
| Studijske zvučne mogućnosti | HippoPlayer, qBittorrent, Hydrogen, treker, beatmaker ([MUSIC.sr.md](MUSIC.sr.md)) |
| Neo škola, Neo Karte, Neo BASIC, kurs jezika, vesti, veza sa telefonom | Isti programi, na običnom hardveru (demoi već u `docs/html/sr/demo`) |
| Pomoć asistenta | Pitaj Neo sa otvorenim modelom na tvom računaru, podrazumevano isključen: verzija 1.2, koraci 668 do 672 (odeljak 3d); demo pokazuje ideju |
| Ormar Pro i Magelan (pravila i automatizacija), Zgusni (arhive), Pločice i Traka | Isto; prvi su posao na radnoj površini |
| Stilovi: Retro, Šok budućnosti i tema Kristal | Prvo Retro; Šok budućnosti i Kristal koliko radna površina dozvoli. Kristal samo uz pisanu licencu autora, DJ Nicka; domaćin je Dijana ([RESIDENTS.sr.md](RESIDENTS.sr.md)) |
| Prekidač Lako/Pro, Dečja soba, veliki profil, pristupačnost | 1.0, uz dečju verziju ([KIDS.sr.md](KIDS.sr.md)) |
| Zvučne teme (Neo osnovna, Kristal, Drvo, Čip) | 1.0, softverski mikser |
| Izgledi: Neo Srebro, Prvi Sto, Kristal, Visok kontrast, ICE, SymbOS, Ambient, Workbench (AROS), AmigaOS 4, Zlatni ormarić, GEOS, Spectrum, Siva kancelarija, Staklo, Retro prozor, Čisto sivo, Meki dok, Inje, GEM, MiNT, Štamparski sto, Lila kontroler, Turbo crna, Noćna mačka, Mesingana radionica, Anarho | 1.0, svaki je jedan fajl teme ([THEMES.sr.md](THEMES.sr.md)) |
| Pro alati: Hronos, Obnova, Brava, Vremeplov (Čuvar), Traži, Riznica | 1.0 (odeljak 3 gore) |
| Grafika, AI i fizika koje je Pro tekst davao namenskim čipovima | Grafička kartica samog računara (Mesa, Vulkan) ili softversko iscrtavanje, lokalni modeli na procesoru, softverska fizika, emulatori |
| Pomoć i korisničko uputstvo | U sistemu, HTML i PDF ([HELP.sr.md](HELP.sr.md)) |

## 3c. Verzija 1.1: podrška hardvera od 2000 do 2027 (dodato 10. decembra 2026)

U planu za 1.1, koraci 635 do 654, oko 41 čovek-mesec, još ništa nije kodirano; detalji i Inspirisano u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) (grupa 6). Bez novih programa; prvo x86_64, ARM netestirano dok se ne javi ARM tester.

| Godine | Šta se dodaje | Koraci |
| --- | --- | --- |
| 2020 do 2027 | USB4 i Thunderbolt 3, 4, 5; napajanje za laptopove (baterija, spavanje, osvetljenje, profili napajanja); tačpedovi, ekrani na dodir, olovke; zvučni DSP-ovi novih laptopova (SOF, SoundWire); kamere (UVC, MIPI); džojpedovi na kabl; TPM 2.0, otisak prsta, FIDO2 ključevi; NPU, samo lokalno i podrazumevano isključen; porodica Raspberry Pi 5 kao cela ploča; RK3588 i SystemReady ARM računari; ECC, moduli memorije, ventilatori i svetla; čitači kartica, eMMC, UFS; skeneri bez drajvera | 635 do 647 |
| 2000 do 2020 | USB 1.1 i 2.0 kontroleri; grafika 2010 do 2020 (Intel HD i UHD, AMD GCN i RDNA 1, NVIDIA Kepler do Turing); starije mrežne kartice na kabl; starije Wi-Fi kartice i USB stikovi; FireWire za muzičare i DV; USB diskete kao `DF0:` i Greaseweazle; `SER:` i `PAR:` | 648 do 654 |

*Inspirisano (nekoliko): Thunderbolt (Intel i Apple, 2011), power-profiles-daemon (GNOME, 2020), libcamera (Linux, 2018), Arm SystemReady (2020), Poseidon USB (Amiga, 2002), FireWire (Apple, 1995), Greaseweazle (2019), AmigaDOS `SER:` i `PAR:` (1985).*

## 3d. Verzije 1.1 i 1.2: podešavanje za najjači hardver, VR i Neo asistent (dodato 11. decembra 2026)

U planu, samo dokumentacija, ništa nije kodirano; detalji i Inspirisano u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) (grupa 6). Bez novih programa.

| Verzija | Šta se dodaje | Koraci | Oko |
| --- | --- | --- | --- |
| 1.1 | Podešeno za najjače AMD, Intel i ARM procesore i grafičke kartice: raspoređivač koji zna jezgra, čiplete, P i E jezgra i NUMA; široki vektori (AVX-512, AVX10, SVE2, SME) u Zgusni, NeoPhoto-u, NeoFilm-u, Sonic Weapon-u i asistentu; najjači ARM (Cortex-X925, Neoverse, Snapdragon X); Vulkan 1.4, keš šejdera, Resizable BAR, AV1 video motori i dve kartice odjednom; kartica *Brzina* u Meraču | 658 do 662 | 12 č-m |
| 1.2 | VR i mešovita stvarnost kroz OpenXR i Monado: Valve Index, Vive i Bigscreen nativno, Quest i Pico kroz WiVRn ili ALVR; ceo radni sto u kacigi bez izmena u programima; VR prikaz u Arkadi, Albumu, NeoFilm-u, Mapi, NeoPhoto-u, Neo BASIC-u i Neo školi; podešavanja udobnosti i strana u SDK-u | 663 do 667 | 14 č-m |
| 1.2 | Neo asistent u Pitaj Neo: otvoreni jezički model (klase OLMo, Apertus, Qwen ili gpt-oss, Apache 2.0 ili MIT, izabran našom probom na srpskom i engleskom) kroz llama.cpp na tvom računaru; podrazumevano isključen, bez naloga, bez oblaka; četiri nivoa pomoći; pretraga veba kroz Mojeek ili SearXNG sa linkovima ka izvorima; AI okviri koje sajtovi guraju se sakrivaju | 668 do 672 | 11 č-m |

*Inspirisano (nekoliko): BeOS niti (1995), Amiga Blitter (1985), OpenXR i Monado (2019), xrdesktop (2019), Virtuality arkadne mašine na Amigi 3000 (1991), llama.cpp (2023), OLMo (2024), ARexx (1987), SearXNG (2021).*

## 3e. Prozor za testere za 1.0; rukopis, dodir, humor i asembler za 1.2 (dodato 11. decembra 2026)

U planu, samo dokumentacija, ništa nije kodirano; detalji i Inspirisano u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Bez novih programa.

| Verzija | Šta se dodaje | Koraci | Oko |
| --- | --- | --- | --- |
| 1.0 | **Testerski sto**: privremeni prozor sa preglednim tekstom umesto Neo DOS ispisa: ime ISO-a i build, *Prijavi grešku* (jedan fajl prijave na stiku, GitHub adresa kao QR kod), *Test zadaci* (lista za trenutni ISO sa Prošlo, Nije prošlo, Preskočeno, izvoz u Markdown, bez Word-a), *Otvori GitHub*; Neo meni › Tester, Pomoć › Testiraj ovaj ISO, `TESTER` | 691 | 0,7 č-m |
| 1.2 | **Rukopis**: polje za pisanje koje uči tvoj rukopis, srpska latinica i ćirilica (deo 1); slobodni redovi postaju tekst kroz mali otvoreni model na računaru (deo 2, može da se pomeri u kasniju verziju) | 692 | 5 č-m |
| 1.2 | **Radni sto za ekrane na dodir**: veće mete dok dodiruješ, dugi pritisak kao desni klik, prevlačenje sa ivica, štipanje za zum, tastatura na ekranu; miš uvek radi | 693 | 3 č-m |
| 1.2 | **Fajl humora za stanare**: jedan uređivi tekstualni fajl po jeziku, rečenice koje izabrani stanar kaže kad je Humor uključen; koristi ga i Šašavi mod | 694 | 1 č-m |
| 1.2 | **Asembler gde merenje pokaže**: Rust ostaje glavni jezik; ručne putanje samo za ulaz prekida i sistemskih poziva, prebacivanje zadataka i kopiranje memorije, svaka sa Rust blizancem i testom | 695 | 1,5 č-m |

*Inspirisano (nekoliko): Ubuntu Apport (2007), Apple Newton (1993), CellWriter (2007), HP-150 (1983), `fortune` (Unix V7, 1979), Talking Moose (Mac, 1986), AmigaOS Exec u 68000 asembleru (1985).*

## 3f. Vraćamo slobodnom softveru: put ka upstream-u (dodato 16. decembra 2026)

Standardna funkcija OS-a (vlasnik, 16. decembar 2026): kad god Neo dopunjuje slobodan program koji isporučuje, rad ide jednim redom: **prvo Neo dodaci i servisi, posle zakrpa upstream-u, fork samo ako upstream odbije**. Strana plana: [UPSTREAM.sr.md](UPSTREAM.sr.md).

| Korak | Šta | Verzija | Oko |
| --- | --- | --- | --- |
| 787 | Neo dodaci za GIMP i Inkscape (NeoPhoto) i Kdenlive (NeoFilm): dodaci, ekstenzije, šabloni, palete, predlošci; javni spisak za upstream, kartica *Neo i upstream* u Riznici, Pomoć › *Neo dodaci i upstream*, Start meni › Sistem › *Vraćamo zajednici*, Neo DOS `UPSTREAM` [1.0] | 1.0 | 1,5 č-m |
| 867 | Talas (Audacity) ide istim putem: prvo Nyquist dodaci i predlošci, pa zakrpe Audacity-ju na GitHub-u (dodato 17. decembra 2026); svi doprinosi na jednom spisku u [UPSTREAM.sr.md](UPSTREAM.sr.md) | 1.0 i 1.1 | u okviru 867 |
| 788 | Zakrpe upstream-u (GNOME GitLab, Inkscape GitLab, KDE Invent, Audacity na GitHub-u) za ono što dodaci ne mogu, srpski prevodi GNOME i KDE timovima, mali javni fork tek posle odbijanja; isti put za svaki FLOSS program koji Neo kasnije doda ili dopuni | 1.1 | 2 č-m |

Inspirisano sa: Fedora „upstream first“ (2008, za proveru), Debian DEP-3 (2009), GIMP dodaci i Script-Fu (1997), Inkscape ekstenzije (2000-e, za proveru), ChromeOS upstream first (2010-e, za proveru). Srpski aspekt: srpski prevodi na ćirilici i latinici stižu do svakog korisnika Linuksa u Srbiji, ne samo do korisnika Nea.

## 3g. Mozak i DreamCatcher kao lični pomoćnik (dodato 16. decembra 2026)

Moto: **„Uči sa tobom, ne umesto tebe.”** Mozak je lokalno pamćenje i pravila, ne čet-bot i ne AI iz oblaka; slobodan razgovor samo kroz Neo asistenta (668 do 672). Ceo opis: [BRAIN.sr.md](BRAIN.sr.md).

- **1.0**: DreamCatcher Beleške umesto Notes widgeta, Win+D odasvud (korak 821).
- **1.1**: Mozak i stranica *Šta znam o tebi* (816), „Neo, uradi” sa planom pre izvršenja (817), „Pokaži mi kako” (818), Razgovor i Radni listovi (819), lestvica pomoći „Prvo ti” (820), šifrovano Stanje mozga (822), sinhronizacija sa Android, iPhone, Windows, Linux i macOS preko otvorenih protokola (823), Selidba telefona (824), NeoGenie (825), IFF i Neo objekti sa vezama (826, 827), `neo-newton.library` (829), moto i SDK (830, 831).
- **1.1, dodato 18. decembra 2026**: svaki profil ima svoj Mozak, dečji profil poseban, deli se samo uz izričit pristanak kroz BBBS, chat ili Hive (895); rezervna kopija i prenos Mozga po istom pravilu, sa napretkom i rastom Mozga (Šegrt → Kalfa → Majstor) pa nastavlja gde je stao, uvek uz lozinku koju biraš upozorenje pri svakom bekapu da lozinku čuvaš na 3 mesta, kao opcioni zaštićeni deo punog bekapa ili sam, sa zaštićenim uvozom (896, jedinstvena funkcija 35); stavka *Mozak…* u svakom programu otvara njegove opcije sa onim što je naučeno i *Poništi*; Mozak nikad ne menja kod programa, samomodifikacija nije u planu (897). Promo rečenica: *„Tvoj Mozak, tvoj profil. Deli se samo kad ti kažeš.”*
- **Dodato 18. decembra 2026 (vlasnik „Sve”)**: pravila privatnosti Mozga (samo lokalno, dozvola za svaku stvar, sažeti odgovori, dnevnik pristupa, zaboravi, šifrovano tvojom lozinkom, nikad marketing; [BRAIN.sr.md](BRAIN.sr.md) odeljak 17) i još 18 primena, koraci 901 do 918: u 1.1 nastavi moj projekat, pamćenje muzičkog studija, mapa veština, pamćenje pristupačnosti, moje reči, kućni računi sa IPS QR, porodični kalendar sa slavom, šta je normalno za moj PC, čuvar privatnosti, Neo BASIC trener, planer za ispite, nađi kako pamtim, veze znanja, jednostavan režim za starije, mesta na slikama; u 1.2 igre na tvom nivou, glasovne beleške, lica na slikama, digitalno nasleđe.
- **1.2**: NeoGenie sa slobodnim opisom (825) i datatype koji se crta u 2.5D i 3D (828), u sinergiji sa Sobom i Prostorom (789 do 805).

## 3h. Biblioteka znanja bez interneta (dodato 17. decembra 2026)

Vikipedija, rečnik i lekcije na disku, bez interneta i bez naloga. Nije nova aplikacija: rano izdanje je ikona i stavka u Pomoći, a puno izdanje čita pakete u postojećem Listaj-u i pretražuje ih iz Pomoć › Nauči. Koraci su upisani u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) (PR #228, vlasnik izabrao 16. decembra 2026 „Rano u 1.0 + puno u 1.1”, potvrdio 17. decembra 2026).

| Korak | Šta | Verzija | Oko |
| --- | --- | --- | --- |
| 748 | Kiwix kao Flatpak u Linux kutiji sa srpskom (ćirilica i latinica) i engleskom Vikipedijom i Vikirečnikom; ikona *Biblioteka znanja* u start meniju, pull-down Pomoć › Biblioteka znanja; paketi se preuzmu jednom ili kopiraju sa USB fleša [lite] | 1.0 | 0,2 č-m |
| 749 | ZIM paketi nativno u Listaj-u (bez Linux kutije), pretraga iz Pomoć › Nauči i iz Traži, linkovi iz Neo škole otvaraju pravi članak, lekcije preko Kolibrija, paketi po profilu (Dečja soba), ažuriranje sa fleša; x86_64 prvo, ARM profil Neo Svuda (581) isto | 1.1 | 1,3 č-m |

Ukupno oko **1,5 č-m**. Inspirisano sa: Kiwix (Kiwix, Linux, Windows, macOS, Android, 2007), libzim i ZIM format (openZIM, 2007), Kolibri (Learning Equality, 2017), Encarta (Microsoft, Windows, 1993), Wikipedia (2001). Srpski aspekt: srpska Vikipedija prva na spisku u izabranom pismu, srpski školski pojmovnik i Vikiknjige na srpskom u istoj pretrazi.

## 4. Performanse na današnjem hardveru (procena)

NBPOS pravi se za x86_64 i ARM (AArch64) računare koji postoje danas. Tri mašine su merilo: **Raspberry Pi 5** kao minimum, PC sa **AMD Zen 2** procesorom kao referenca i PC sa **Intel Core 10. generacije** kao njen Intel ekvivalent.

Ovo su inženjerske procene za planiranu radnu površinu 1.0, izvedene iz onoga što slični sistemi (Haiku, laka Linux okruženja, Raspberry Pi OS) postižu na istom hardveru. To su ciljevi, ne merenja: današnji kod pokazuje tek prvi sto, a prenos na Raspberry Pi 5 još nije počeo (ARM radi u QEMU `virt`). Izveštaji sa pravih računara ([REAL-PC-TEST.sr.md](REAL-PC-TEST.sr.md)) zameniće ih izmerenim brojevima.

| | **Raspberry Pi 5**, 8 GB (minimum) | **Intel Core 10. gen.** (Comet Lake, npr. Core i5-10400 sa grafikom UHD 630), 16 GB | **AMD Zen 2** (Ryzen 3000, npr. Ryzen 5 3600 sa grafičkom karticom srednje klase), 16 GB (referenca) |
| --- | --- | --- | --- |
| Procesor | 4 × Cortex-A76, 2,4 GHz | 6 jezgara, 12 niti, do 4,3 GHz | 6 jezgara, 12 niti, do 4,2 GHz |
| Od paljenja do stola | oko 10–15 s sa NVMe ili USB SSD-a, 20–30 s sa microSD kartice | oko 5–8 s sa SSD-a | oko 5–8 s sa SSD-a |
| Glatka radna površina na 60 Hz | 1080p sa svim efektima; 1440p i 4K sa smanjenim staklom i senkama | 1440p sa svim efektima; 4K sa manje efekata | 4K sa svim efektima; 1440p na 120–144 Hz |
| Pokazivač i prevlačenje prozora | 60 slika u sekundi, pokazivač kasni najviše jednu sliku | isto | isto, do 144 Hz na brzim monitorima |
| Otvorenih prozora pre nego što išta uspori | oko 15–20 | oko 40 | 50 i više |
| Pokretanje izvornog Neo programa (Ormar, Pero, Abakus) | manje od 1 s | manje od 0,3 s | manje od 0,3 s |
| Memorija za sto i nekoliko programa | oko 400–600 MB | oko 400–600 MB | oko 400–600 MB |
| Programi iz Linux boxa (Flatpak) | kancelarija, pregledač sa desetak kartica, Album (gThumb), NeoPhoto (GIMP) bez problema; NeoFilm (Kdenlive) 1080p uz proxy fajlove; 3–4 teška programa istovremeno | svi; NeoFilm 4K uz proxy fajlove | svi; NeoFilm 4K, renderovanje na grafičkoj kartici |
| Igre | Frozen Bubble, Wesnoth i Neo 2D igre punom brzinom; SuperTuxKart i Luanti 720p–1080p na niskim podešavanjima, 30–60 fps; 0 A.D. male mape | SuperTuxKart i Luanti 1080p na srednjim; 0 A.D. srednje mape | 1080p–1440p na visokim |
| Arkada (emulatori) | DOSBox, ScummVM, FS-UAE (Amiga 500 i 1200) punom brzinom; MAME za većinu igara iz 1980-ih i ranih 1990-ih; RetroArch do PlayStation 1 | MAME za skoro sve 2D igre; RetroArch do Nintendo 64 i Dreamcast | do PlayStation 2 i GameCube u većini igara |
| Lokalni modeli („Pitaj Neo”, govor) | govor sa malim modelima; jezički model od 1–3 B, nekoliko tokena u sekundi | model od 3–4 B, oko 8–12 tokena u sekundi | model od 7–8 B, oko 6–10 tokena u sekundi na procesoru, brže na grafičkoj kartici |
| Otvoreni prevod, jedna strana (~500 reči) | oko 5–15 s | oko 1–3 s | oko 1–3 s |
| Potrošnja na stolu | oko 4–8 W | oko 25–40 W (ceo PC) | oko 40–60 W sa grafičkom karticom |

Napomene:
- **Raspberry Pi 5 sa 4 GB** pokreće isti sto, sa manje istovremeno otvorenih programa iz Linux boxa. Raspberry Pi 4 i stari PC računari (Neo Oživi, otprilike od 2012) pokreću NBPOS sa isključenim efektima.
- **Zen 2 sa ugrađenom grafikom** (Ryzen 4000 i 5000 APU, npr. Ryzen 5 4600G, i laptopovi sa Ryzen 5 4500U) su između Intel i Ryzen kolone: procesor reference, grafika blizu Intel UHD 630 ili malo bolja.
- Intel kolona je ekvivalent AMD reference po procesoru; razlika između te dve kolone je uglavnom grafička kartica.

## 5. Šta samo NBPOS radi (jedinstvene funkcije)

Na posebnoj strani, [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md), uz svaku stavku i ono što joj je najbliže u drugim sistemima. Ukratko:

1. Vidžeti kao ekran iza programa (Pro režim)
2. Amiga povlačenje ekrana na današnjim PC-jevima
3. Prozori pamte monitor po njegovom identitetu
4. Profili monitora jednim klikom, sa tim koji program ide gde
5. Video zid bez posebnog programa
6. Jedan prozor prikazan na drugom monitoru, ostatak stola privatan
7. Otvoreni prevod desnim klikom, bez interneta
8. Jezik se menja dok radiš
9. Dijana, stanarka koja nikad ne prekida [gotovo, prvi deo]
10. Tri navike za reset odjednom (DOS, Amiga, RISC OS) [gotovo]
11. Svaki program kaže na čemu je zasnovan
12. Mreža kao tip podataka
13. Udaljeni server je ikona diska sa imenom
14. Samo drajveri koji tvom hardveru trebaju
15. Pametno spuštanje: odredište pokaže šta će uraditi pre nego što pustiš, pretvara u letu, Polica za odlaganje, isti modifikatori svuda
16. Smisao za humor koji se može isključiti [gotovo, prvi deo]
17. Jedan dokument u tri režima (običan tekst, Markdown, HTML), pravo u mejl (Pero i Pismo)
18. Razgovor: čet i fajlovi na lokalnoj mreži bez naloga
19. Svaka adresa je mesto: klik na adresu u bilo kom programu je otvara u Mapi, bez interneta
20. Instaler koji ceo plan pokaže običnim rečenicama i može da vrati ono što je dodao
21. Pokretanje sistema koje možeš da pročitaš, izmeniš i vratiš: meni pri pokretanju i Uređivač pokretanja sa cenom svakog reda
22. Tvoja podešavanja kao verzije: podešavanja svakog programa u njegovom `ENV:` folderu, deset verzija unazad, ažuriranje ih nikad ne dira
23. Jedan video, tri posla: original bez gubitka, proksiji i AV1 objava u NeoFilm-u, *Konvertuj u…* desnim klikom na bilo koji video
24. Vremeplov: vraćanje koje pokaže prošlost pre nego što odeš tamo (Sto tada i sada, spisak promena), dve potvrde i povratna karta, u fajlu koji svaki sistem može da otvori
25. Pomoć koja zna odakle dolaziš: jedna pretraga za pomoć, menije, Podešavanja i fajlove, i strane *Ako prelazite sa…* za Windows, Mac, Linux, Amigu i 8-bitne klasike
26. Deljenje među ljudima bez oblaka i bez naloga, blizu ili daleko, čak i bez interneta (Dodaj dalje i Košnica), uz uklanjanje podataka sa slika pre nego što išta ode
27. Podešeno za ovaj PC, sa dokazom: celi poslovi izmereni na tvom računaru, ostaje samo ono što pomaže, stubići pre i posle, a vraća se samo (planirano za 1.0, korak 1477)

## 6. Lajtmotiv i slogani (marketing)

Zvanični lajtmotiv, od 29. novembra 2026:

> **Lako za oko, lako za ruku, lako za rad, i prava zabava.**

- **Lako za oko:** mirni, čitljivi ekrani (Neo Silver, Prvi sto, ICE Look). **Lako za ruku:** isti tasteri i meniji svuda, Dijana koja nikad ne prekida. **Lako za rad:** jedan program za jedan posao, više u njemu. **Prava zabava:** igre, retro, Skrivena škrinja.
- Slogani koji idu uz njega: *Samo otvori kutiju s alatom i radi.* · *Najbolji fajlovi su tvoji: da ih gledaš, koristiš i praviš.* · *Majstor za sve.* · *Lako čuvanje podataka.* · *Put kroz vreme: nazad u prošlost, lako; nazad u budućnost.* (Vremeplov, [BACKUP.sr.md](BACKUP.sr.md))
- **Podcelina Retrofutura** (30. novembar 2026): glavni slogan *Napred u prošlost.*, za propagandni materijal *Nadograđena nostalgija.*, zajedno sa lajtmotivom *Zen futur-retra*; drugi red *Premotaj. Razvij. Ubrzaj.* · *Bezvremeno, a ipak ispred vremena.* · *Stari šmek, nova snaga.* Ime sistema ostaje Neo Boing Platinum OS ([RETROFUTURE.sr.md](RETROFUTURE.sr.md)).
- Gde se pojavljuje: ispod naslova README-a i u brošuri; na **ekranu pri paljenju** ispod imena *Neo Boing Platinum OS* (sitnim slovima, u planu uz komad platine, [EASTER-EGGS.sr.md](EASTER-EGGS.sr.md)); na dobrodošlici pri prvom pokretanju, u O sistemu i na kraju videa. Moto *Svaka ideja ima svoje mesto* ostaje uz DreamCatcher.
- **Retro, ali spreman za budućnost** (*Retro but future ready*, vlasnik usvojio 16. decembra 2026): moto celog sistema uz lajtmotiv; izgled i navike klasika na osnovi koja napredni hardver (3D na jakim grafičkim karticama, NPU kroz lokalni, offline Neural API, tihi čipovi za Mozak, sistemski offload, posebne instrukcije po poslu) koristi **samo kao dodatak**: sve radi i bez njega, vidiš koji čip radi i možeš da ga isključiš, ništa ne ide u oblak, i u proizvodu nema AI iz oblaka kompanije. Analiza i koraci 832 do 840 (u roadmapu od 17. decembra 2026): [FUTURE-READY.sr.md](FUTURE-READY.sr.md). Inspired by: Amiga čipovi (Commodore, 1985), Core ML (Apple, 2017).
- **Tri parole za promociju** (vlasnik usvojio 17. decembra 2026), idu zajedno ovim redom: 1. izgled, *Retro izgled, lokalni mozak.*; 2. asistent, *Asistent radi na tvom računaru. Offline.* (Neo asistent, verzija 1.2, pa do tada uz „stiže u 1.2“); 3. cela slika, moto *Retro, ali spreman za budućnost.* Engleski: *Retro look, local brain.* · *Your assistant runs on your PC. Offline.* · *Retro but future ready.* Tabela i napomene: [README.sr.md](../README.sr.md#tri-parole-za-promociju). Inspired by: local-first softver (esej Ink & Switch, 2019).
- **3 načina za svaki posao** (vlasnik usvojio 18. decembra 2026; engleski *3 ways to do things.*): grafikom (radni sto), DOS komandama (Neo DOS) i u programskom jeziku BASIC (Neo BASIC), sve dostupno iz sva tri. Šala za plan promocije: *Više je puteva do cilja.* (engleski *More ways to compute a cat, instead of skinning it.*). Tabela: [README.sr.md](../README.sr.md#tri-načina-za-svaki-posao). Inspired by: AmigaOS (Workbench, AmigaShell i ARexx, 1987).
- Uz Grim Reaper (dodato 2. decembra 2026): *Brz. Bezbedan. Radi. (Osim ako te ne uhvati Grim Reaper, a i tada ode samo taj jedan program.)* Na engleskom: *Fast. Safe. Works. (Unless you catch a Grim Reaper.)*
- **Neo Zen** (dodato 30. novembra 2026): deset redova o tome kako gradimo, parola *Neo Zen: manje čekanja, više stvaranja*, nadimak *mirni OS*; kako NBPOS danas pošteno stoji prema Windows 11 i Linuxu: [NEO-ZEN.sr.md](NEO-ZEN.sr.md), [COMPARISON.sr.md](COMPARISON.sr.md). Inspirisano: Zen of Amiga (Amiga korisnici), Amiga User Interface Style Guide (Commodore, 1991), The Zen of Python (2004).
- **Vraćamo zajednici** (dodato 16. decembra 2026): *Gradimo na slobodnom softveru i vraćamo.* Za README, brošuru i lansiranje 1.0; put ka upstream-u iz koraka 787 i 788, [UPSTREAM.sr.md](UPSTREAM.sr.md).
- **Ukrasi za oko po klasi karte** (dodato 2. decembra 2026, MID): profili Isključeno, Mirno (podrazumevano) i Puno, plus Po meri, klase karata 0 do 3 (bez drajvera, integrisana, starija namenska, moderna namenska), 36 efekata svaki sa cenom i zaslugama, traka budžeta efekata, čuvar koji spušta nivo i kaže to, Win+Shift+F12 gasi sve; *kvalitet je besplatan, pokret se bira*: [EYE-CANDY.sr.md](EYE-CANDY.sr.md). Inspirisano: KDE Plasma KWin efekti (KDE 4.0, 2008. i dalje), MUI (Stefan Stuntz, Amiga, 1993), MUI 4 alfa providnost i prelivi (MorphOS, 2005), Compiz (Linux, 2006), Exposé (Mac OS X 10.3, 2003), Aero (Windows Vista, 2007), Galaksija (Jugoslavija, 1983).

### Rad po zadatku, Soba i 3D radni sto (dodato 16. decembra 2026)

- **Prefs čvorišta** (1.0, koraci 789 i 790): 8 čvorišta sa lakim izborima, *Više…* na istom mestu, Napredno kao prekidač; najviše jedan nivo podmenija.
- **Zadatak** u DreamCatcher-u (1.1, 791): otvori, odloži i završi zadatak sa prozorima i fajlovima; `TASK` u Neo DOS-u i Neo BASIC-u.
- **„Šta želiš da uradiš?”** sa planom i *Poništi* (792), **Uđi u fajl** (793), „ovo/ovde” glasom i mišem (794, 1.2), ambijentalni okidači isključeni podrazumevano (795).
- **Soba (2.5D)** mod radnog stola za obične računare (798, 1.1) i **Prostor (3D)** sa VR-om (800, 1.2); biblioteke `neo-25dgui`, `neo-3dsound`, `neo-3dgui` (796, 797, 799); igre Kristal: Dragulji, Atomi, Arena 22, Orbita (801 do 804). Detalji: [TASK-3D.sr.md](TASK-3D.sr.md).
- **Arena 22 raste** (31. decembar 2026, koraci 1639 do 1646, planirano): još četiri droida (*Osa*, *Kornjača*, *Krtica*, *Pauk*), pet oružja i jedno novo svake runde, zidovi, stubovi i prozori Beograda na vodi koji se ruše, više fizike (težina, lanci eksplozija, olupine kao zaklon; voda, vetar i tkanina u 1.2), ekran nadogradnje koji čeka tebe i nudi jednu od tri kartice, svoj zvuk za svakog droida i svako oružje uz *Zvuk na ekranu*, a u 1.1 Radionica arene za tvoje runde; svaki deo se uključuje ili podešava u Podešavanja › Igre. Detalji: [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), [ACHIEVEMENTS.sr.md](ACHIEVEMENTS.sr.md) 11.3.

## Strane plana

[NEO-ZEN.sr.md](NEO-ZEN.sr.md) · [EYE-CANDY.sr.md](EYE-CANDY.sr.md) · [COMPARISON.sr.md](COMPARISON.sr.md) · [NETWORK-DATA.sr.md](NETWORK-DATA.sr.md) · [AMIGA.sr.md](AMIGA.sr.md) · [CLASSIC-MAC.sr.md](CLASSIC-MAC.sr.md) · [BEOS-HAIKU.sr.md](BEOS-HAIKU.sr.md) · [RISC-OS.sr.md](RISC-OS.sr.md) · [MUSIC.sr.md](MUSIC.sr.md) · [CREATIVE-APPS.sr.md](CREATIVE-APPS.sr.md) · [APP-NAMES.sr.md](APP-NAMES.sr.md) · [KIDS.sr.md](KIDS.sr.md) · [RAD.sr.md](RAD.sr.md) · [GAMES.sr.md](GAMES.sr.md) · [HELP.sr.md](HELP.sr.md) · [BACKUP.sr.md](BACKUP.sr.md) · [CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md) · [RESIDENTS.sr.md](RESIDENTS.sr.md) · [SYSTEM7-REFERENCE.sr.md](SYSTEM7-REFERENCE.sr.md) · [BUILD-ISO.sr.md](BUILD-ISO.sr.md) · [HANDOFF.sr.md](HANDOFF.sr.md) · [MULTI-MONITOR.sr.md](MULTI-MONITOR.sr.md) · [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md) · [PLAN9.sr.md](PLAN9.sr.md) · [DREAMCATCHER.sr.md](DREAMCATCHER.sr.md) · [TOGETHER.sr.md](TOGETHER.sr.md) · [EVERYDAY-APPS.sr.md](EVERYDAY-APPS.sr.md) · [WRITE-SEND-TALK.sr.md](WRITE-SEND-TALK.sr.md) · [TASKS.sr.md](TASKS.sr.md) · [MAP.sr.md](MAP.sr.md) · [MORPHOS.sr.md](MORPHOS.sr.md) · [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md) · [INSTALLER.sr.md](INSTALLER.sr.md) · [ADVANCED.sr.md](ADVANCED.sr.md) · [NEO-DOS.sr.md](NEO-DOS.sr.md) · [MORE-IN-EACH.sr.md](MORE-IN-EACH.sr.md) · [NEO-BASIC.sr.md](NEO-BASIC.sr.md) · [THEMES.sr.md](THEMES.sr.md) · [GRAPHICS.sr.md](GRAPHICS.sr.md) · [FILESYSTEM.sr.md](FILESYSTEM.sr.md) · [MODERN-OS.sr.md](MODERN-OS.sr.md) · [SCULPT.sr.md](SCULPT.sr.md) · [RETROFUTURE.sr.md](RETROFUTURE.sr.md) · [THEME-KIT.sr.md](THEME-KIT.sr.md) · [SCREEN-RECORDER.sr.md](SCREEN-RECORDER.sr.md) · [UPSTREAM.sr.md](UPSTREAM.sr.md) · [FUTURE-READY.sr.md](FUTURE-READY.sr.md)

## Konceptni hardver (odvojeno, nije potreban)

> **Konceptni hardver.** Vizija budućeg namenskog računara. Ništa od toga ne postoji, ništa gore ne zavisi od toga, i sve mogućnosti gore rade na običnim x86_64 i ARM računarima. Ni Neo asistent (otvoreni model na tvom računaru, verzija 1.2) nije deo toga: radi na običnim računarima.

- Ploče **Neo 500, 2000 i 4000**, ručni računar **NeoPocket** i Neo 100, računar u tastaturi, sa izmenljivom Neo karticom i Autokonfigom.
- Neo paket čipova (grafika VSA-6000, Zrak, Panorama, Njutn fizika, Kopernik, Neuron AI, Orfej zvuk, Kurir, Hronos i Sef), FPGA jezgra (servis Kameleon, jezgra u Arkadi) i x86 modul Satelit.
- Hardverski prekidači privatnosti sa LED-om, kamere Oko, kertridži i Džepić, ležište za UHD Blu-ray i M-DISC, Sunce stanica, Neo Automat, e-ink Dvolik.
- Hardverski dodaci za mogućnosti sistema: RAD: koji preživljava nestanak struje, efekti stakla i fizike u hardveru. Na običnim računarima iste mogućnosti rade u softveru (odeljak 3b).

Detalji: [CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md).
