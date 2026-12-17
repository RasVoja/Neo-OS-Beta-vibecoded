# Moderna konkurencija: šta NBPOS uzima od današnjih sistema

[English](MODERN-OS.md) · **Srpski** · Istraživanje i plan, 29. novembar 2026.

Najveći deo NBPOS-a uči od klasika (AmigaOS, klasični Mac, BeOS, RISC OS, Plan 9). Ova strana gleda na drugu stranu: na sisteme i projekte koji su novi ili se još razvijaju 2026, i svakom postavlja jedno pitanje: *šta radi što bi idealni OS učinilo boljim, a šta ne treba da kopiramo?* Vlasnik je pitao za FlowOS, HexOS, AnyVM i „Anywhere OS”; dodali smo istraživačke sisteme koji su najvažniji za „OS sa ljudskim licem” (Redox, Theseus, Fuchsia, Qubes OS, NixOS, MINIX 3).

Sve što odavde uzimamo je **[lite]**: samo softver, na običnim x86_64 i ARM računarima, Neo hardver nije potreban. Koraci kodiranja **355 do 360** su na kraju. Svaka ideja nosi svoj *Inspirisano* (Inspired by) kredit.

## Na prvi pogled

| Sistem | Šta je (2026) | Jedna ideja vredna preuzimanja | NBPOS korak |
| --- | --- | --- | --- |
| **FlowOS** | Desktop koji radi u veb pregledaču | Tvoj sto dostupan iz bilo kog pregledača | 355 |
| **Friend OS** i ideja „Anywhere OS” | „Meta OS” u pregledaču; OS kom pristupaš odasvud | Isto, ali na *tvom* računaru, nikad u tuđem oblaku | 355 |
| **HexOS** | Prijatno lice za TrueNAS kućne servere | Kućni server u par klikova, rezervna kopija kod prijatelja | 356 |
| **AnyVM** | Jedna komanda podiže BSD, Haiku, Plan 9, Redox, RISC OS u QEMU-u | Drugi sistemi kao gosti, jednim klikom | 357 |
| **Redox OS**, **MINIX 3** | Rust mikrokernel OS; mikrokernel OS koji sam sebe leči | Drajveri koji padnu i vrate se a da ti ne primetiš | 358 |
| **Theseus OS** | Istraživački OS koji menja svoje delove dok radi | Ažuriranje sistemskog servisa bez restarta | 358 |
| **NixOS** | Ceo sistem opisan u jednom fajlu | Cela tvoja postavka kao jedan recept koji nosiš na novi PC | 358 |
| **Qubes OS** | Bezbednost kroz izolaciju, okviri prozora obojeni po poverenju | Boja prozora govori koliko programu veruješ | 359 |
| **Fuchsia** | Guglov OS zasnovan na sposobnostima (capabilities) | Kartica dozvola običnim rečima pre prvog pokretanja | 359 |
| **Android, macOS, Guglova istraživanja** | Živi titlovi, pristup prekidačem, pokazivač glavom | Titlovi, prekidači i miš glavom, sve na samom uređaju | 360 |

## Sistemi

### FlowOS (veb desktop, 2020-te)
**Šta je:** „prilagodljivi webOS”, desktop otvorenog koda sa prozorima, programima i fajl sistemom koji radi u kartici pregledača, napravljen na WinBox-u (prozori), BrowserFS-u (fajlovi) i veb proksiju Ultraviolet. MIT licenca, GitHub organizacija Flow-Works, više održavalaca kroz godine i posebna linija FlowOS Legacy. To je hobi projekat, ne pravi OS: ispod nema kernela, pregledač je kernel.

**Šta je dobro:** nula instalacije. Svako sa pregledačem odmah vidi desktop, na školskom PC-ju, Chromebook-u ili telefonu.

**Šta NBPOS uzima:** dve stvari. (1) **Neo u kartici**: naši HTML demoi već prikazuju NBPOS u pregledaču; prerastaju u jedan *živi* demo sto (WebAssembly verzija Neo Kit crtanja, prave Neo DOS komande na izmišljenom disku) sa linkom iz README-a, da radoznala osoba proba NBPOS pre nego što preuzme ISO. (2) **Prozor u moj Neo** (ispod, Friend OS).

**Šta ne uzimamo:** veb proksi za zaobilaženje školskih filtera. NBPOS je za škole, ne protiv njih.

*Inspirisano: FlowOS (veb desktop, 2020-te).*

### Friend OS (Friend Software Labs, 2014; otvoren kod 2017) i „Anywhere OS”
**Šta je:** Friend OS je „meta operativni sistem”: serversko jezgro (Friend Core, u C-u) i HTML5 desktop (Friend Workspace) koji otvaraš iz bilo kog pregledača. Poslednje navedeno izdanje je 1.2.8 (decembar 2021), pa je sada tih. „Anywhere OS” nije jedan proizvod; Forrester (2022) je tim izrazom nazvao OS koji je *u oblaku, dostupan iz drugog OS-a i odmah dostupan svuda*, sa primerima Windows 365 Cloud PC i ChromeOS Flex.

**Šta je dobro:** tvoj sto ide za tobom. Kod prijatelja si, u školi ili na telefonu, a tvoj sto, fajlovi i programi su na jedan link.

**Šta NBPOS uzima:** **Prozor u moj Neo** (EN *Window to my Neo*). Podešavanja › Deljenje › *Pristupi ovom računaru iz pregledača*. Tvoj NBPOS računar sam šalje svoj sto pregledaču (u stilu noVNC-a, preko WebSocket-a i TLS-a), prvo samo u kućnoj mreži, kasnije preko tvog sopstvenog posrednika ili WireGuard veze, nikad preko servera neke Neo firme. Svaki uređaj se jednom upari kodom prikazanim na Neo ekranu; Brava pokazuje ko je povezan; traka na pravom ekranu kaže „gleda se sa: telefon od Ane” dok traje. U Dečjoj sobi podrazumevano isključeno.

**Šta ne uzimamo:** oblak. „Anywhere OS” koji živi u tuđem centru podataka je iznajmljen računar; Neo ostaje tvoj, prvo radi bez mreže i radi i kad se izvuče mrežni kabl. Friend OS je ubacio i blokčejn token; ništa slično u Neo-u.

*Inspirisano: Friend OS (Friend Software Labs, 2014/2017), FlowOS (veb desktop, 2020-te), Windows 365 Cloud PC (Microsoft, 2021), VNC (Olivetti and Oracle Research Lab, 1998), noVNC (2010).*

### HexOS (Eshtek, najavljen 2024)
**Šta je:** plaćeni, prijatni sloj za upravljanje na TrueNAS SCALE-u za kućne servere, prvi partner programa „Powered by TrueNAS” (jul 2024). Vođeno podešavanje diskova, programi jednim klikom (Plex, Jellyfin), a u ažuriranju iz novembra 2026 pregledač fajlova, šifrovanje foldera, grafikoni procesora i memorije, virtuelne mašine sa URL-a i **Buddy Backup**: šifrovana kopija tvojih podataka na HexOS kutiji prijatelja. Cena 199 dolara doživotno u ranom pristupu, posle 299. Recenzije sredinom 2026. su ga zvale sporim u isporuci; novembarsko ažuriranje je to sustiglo.

**Šta je dobro:** NAS za ljude koji nisu NAS ljudi. Kažeš *šta* hoćeš (fotografije na sigurnom, filmovi na televizoru), ne *kako* (RAID nivoi, skupovi podataka, ACL).

**Šta NBPOS uzima:** **Kućni server** (EN *Home Server*), režim Podešavanja i Ormara, ne nov program (pravilo „rasti program”). Izaberi diskove, izaberi „čuvaj dve kopije” ili „neka bude brzo”, štikliraj *Fotografije*, *Filmovi*, *Rezervne kopije za ovu kuću*; NBPOS pravi preslikani skup (btrfs RAID1 ili ZFS ogledalo gde licenca i kernel dozvoljavaju), deljene foldere (`NAS:` na svakom drugom Neo-u u kući, preko `p9fs`-a, i SMB za Windows i Mac), Jellyfin za televizor i Vremeplov rezervne kopije ostalih PC-jeva. **Kopija kod druga** (Buddy Backup) je novi cilj za Vremeplov (ranije Čuvar): šifrovana kopija (u stilu restic-a, ključ nikad ne napušta tebe) na NBPOS prijatelja preko Syncthing-a ili veze Prozora, a obe strane biraju koliko prostora pozajmljuju.

**Šta ne uzimamo:** onlajn nalog da bi kod kuće došao do svojih fajlova. HexOS-ov lokalni pristup je 2026. i dalje išao kroz njegov onlajn identitet; u NBPOS-u kućni server radi sa isključenim internetom, zauvek, i besplatan je.

*Inspirisano: HexOS (Eshtek, 2024), TrueNAS SCALE (iXsystems, 2022), CrashPlan rezervne kopije kod prijatelja (Code42, 2007), Syncthing (2013), restic (2015).*

### AnyVM (anyvm-org, 2020-te)
**Šta je:** „Pokreni bilo koju VM bilo gde”: jedan Python fajl koji preuzme gotovu sliku sistema i podigne je u QEMU-u na Linux-u, macOS-u ili Windows-u. FreeBSD, OpenBSD, NetBSD, illumos, Haiku, Hurd, Plan 9, ReactOS, RISC OS, Redox i mnogi Linux sistemi. Daje veb VNC na `localhost:6080`, deli folder sa gostom (rsync, sshfs, NFS, 9p i drugi) i pokreće komandu u gostu posle `--`. MIT licenca.

**Šta je dobro:** muzej operativnih sistema, svaki na jedan red. Savršeno za OS koji voli svoje pretke.

**Šta NBPOS uzima:** **Gosti** (EN *Guests*), režim Linux kutije (mesta gde NBPOS već pokreće Linux programe), ne nov program. Polica slobodnih sistema sa njihovim logotipima: Haiku, AROS, FreeDOS, Plan 9 (9front), Redox, RISC OS Direct gde licenca dozvoljava, ReactOS, jedan BSD. Jedan klik preuzme proverenu sliku (potpisan spisak u Riznici, prikazane kontrolne sume), pokrene je pod KVM-om u Neo prozoru i u Ormaru veže `GOST:` za njen deljeni folder preko 9P-a, koji `p9fs` već govori. Neo DOS dobija `GUEST HAIKU`, `GUEST LIST` i `GUEST REDOX RUN "uname -a"`. Strana Klasici (za ljubitelje Amige, Maca, BeOS-a, RISC OS-a) vodi pravo do nje; Dečja soba je prikazuje kao „muzej računara”.

**Šta ne uzimamo:** vlasničke slike (stari Mac OS ROM-ovi, Kickstart, Windows). Neo nudi samo ono što je slobodno za davanje; korisnik koji ima licencu može da doda svoju sliku prevlačenjem.

*Inspirisano: AnyVM (anyvm-org, 2020-te), QEMU (Fabris Belar, 2003), GNOME Boxes (2011), UTM galerija (macOS i iOS, 2019).*

### Redox OS (2015) i MINIX 3 (2005): drajveri koji se vraćaju
**Šta je:** Redox je Unix-oliki mikrokernel OS pisan u Rust-u, MIT licenca, i 2026. brzo napreduje: sam na sebi je preveo Rust i Cargo (januar), dobio Vulkan i Node.js (februar), bolju podršku za pravi hardver (april), GTK3 pozadinu i razlomljeno skaliranje za svoj Orbital desktop (jun), API nalik io_uring-u i NUMA (avgust). Drajveri mu rade kao obični korisnički programi, a svaki resurs ima *šemu* nalik URL-u (`file:`, `tcp:`, `disk:`), vrlo blisku imenima uređaja na Amigi. MINIX 3 (grupa Endrjua Tanenbauma, 2005) je dodao *server reinkarnacije*: kad drajver padne, ponovo se pokrene i sistem nastavlja.

**Šta je dobro:** pokvaren drajver je štucanje, ne pad.

**Šta NBPOS uzima:** Tvrđava već drži drajvere van kernela (Rust servisi na seL4, kasnije Genode). Korak 358 dodaje **Čuvara sistema** (EN *Guardian*): prati svaki drajver i servis, pokrene palog za manje od sekunde, ponovi otvorene zahteve koje može i kaže to običnim rečima u Traci („Drajver za zvuk se spotakao i vratio se”). Tri pada u minuti i staje, zadrži staru verziju i ponudi da pošalje izveštaj. Redox-ove šeme potvrđuju Neo DOS imena uređaja koja već imamo (`NET:`, `ENV:`, `CD0:`); promena nije potrebna, samo kredit.

Napomena o imenu: program za rezervne kopije se sada zove Vremeplov (ranije Čuvar), pa ime *Čuvar sistema* ne zbunjuje; u meniju piše samo „Sistem se oporavio”.

*Inspirisano: MINIX 3 server reinkarnacije (Vrije Universiteit Amsterdam, 2005), Redox OS (2015), Erlang/OTP nadzornici (Ericsson, 1998).*

### Theseus OS (Rajs i Jejl, 2020)
**Šta je:** istraživački OS u Rust-u (OSDI 2020) sastavljen od mnogo sitnih ćelija koje mogu da se zamene dok sistem radi („živa evolucija”), sa skoro nimalo stanja koje prelazi granice ćelija, pa deo može da se zameni ili oporavi bez ponovnog pokretanja.

**Šta NBPOS uzima:** **Zamena bez restarta** u Obnovi, za Neo-ove sopstvene servise: nova verzija mrežnog servisa, Tipova podataka ili Trake učita se pored stare, otvoreni portovi pređu na nju, a stara ode. Pun restart treba samo za sam kernel Tvrđava. *Šta je novo* u Obnovi kaže koja ažuriranja su zamenjena uživo.

*Inspirisano: Theseus OS (Kevin Bus i Lin Džong, Rice University i Yale, OSDI 2020), Erlang učitavanje koda u radu (Ericsson, devedesete), Linux livepatch (2015).*

### NixOS (Elko Dolstra, Nix 2003, NixOS 2006)
**Šta je:** ceo sistem, paketi i podešavanja, zapisan u jednom fajlu; izgradi ga ponovo bilo gde i dobiješ isti sistem. Svaka promena je nova *generacija* u koju možeš da se vratiš pri pokretanju (to već navodimo kao uzor za verzije `ENV:`-a).

**Šta NBPOS uzima:** **Neo recept** (EN *Neo Recipe*), bez programskog jezika. Podešavanja › *Ponesi svoj Neo* zapiše jedan čitljiv tekstualni fajl: programi instalirani iz Riznice, tema, Traka, podešavanja iz `ENVARC:`-a, deljenja Kućnog servera, Gosti. Na novom PC-ju instaler (ili `RECIPE APPLY` u Neo DOS-u) ga pročita, pokaže plan rečenicama kao što instaler već radi i napravi isti Neo. Dokumenti putuju sa Vremeplovom, ne u receptu.

Još od NixOS-a (17. decembar 2026): paketi po grupama, Riznica kao polica, generacije programa, *Probaj*, koraci 878 do 884, [NIXOS.sr.md](NIXOS.sr.md).

*Inspirisano: NixOS (Elko Dolstra, 2003/2006), Fedora Kickstart (Red Hat, 1999), Apple Migration Assistant (2003).*

### Qubes OS (Invisible Things Lab, 2012)
**Šta je:** „razumno bezbedan operativni sistem”: svaki posao radi u svojoj lakoj virtuelnoj mašini, a okvir svakog prozora ima boju domena iz kog dolazi (crveno za nepouzdano, zeleno za bankarstvo i tako dalje), pa lažni prozor ne može da se pretvara da je pouzdan.

**Šta NBPOS uzima:** nov UI model koji nismo videli ni u jednom retro OS-u: **Boje poverenja** (EN *Trust colours*). Tanka traka u naslovnoj liniji koju bira sistem i koju program ne može da prefarba: bez boje za Neo-ove programe, plava za programe iz Riznice, ćilibarna za programe iz Linux kutije ili Flatpak-a, crvena za preuzet program koji Neo ne poznaje, ljubičasta za Gosta ili Prozor u moj Neo. Dijaloge za lozinku i Bravu crta samo sistem i uvek nose Neo znak, pa program ne može da ih lažira. U temama kao Workbench Look boja je mala zastavica u uglu, da izgled ostane veran.

*Inspirisano: Qubes OS (Joana Rutkovska, Invisible Things Lab, 2012), Windows UAC bezbedna radna površina (Microsoft, 2007).*

### Fuchsia (Google, javno od 2016)
**Šta je:** Guglov OS zasnovan na sposobnostima, na mikrokernelu Zircon, isporučen na uređajima Nest Hub. Svaka komponenta dobija samo sposobnosti koje njen manifest traži i koje joj roditelj prosledi; nema globalnog fajl sistema po kom bi lutala. Izdanja se nastavljaju i 2026 (F30 u aprilu, F31 u julu).

**Šta NBPOS uzima:** Tvrđava ima istu osnovu (seL4 sposobnosti, Genode rutiranje), pa je nov deo njeno lice: **kartica dozvola**. Pre prvog pokretanja programa Brava pretvori njegov manifest u četiri obična reda sa ikonama, na primer *„Vidi: tvoj folder Slike. Razgovara sa: internetom. Čuje: mikrofon, samo kad pritisneš. Nikad: tvoju Poštu.”* Svaki red može da se isključi; program tada dobija prazan odgovor, ne pad. Kartica može ponovo da se vidi iz Info prozora programa.

*Inspirisano: Fuchsia manifesti komponenti i rutiranje sposobnosti (Google, od 2016), Android dozvole u radu (Google, 2015), Flatpak portali (2016).*

### Pristupačnost iz današnjih telefona i istraživanja
Pristupačnost je već čvrsto obećanje (koraci 150 do 159: visok kontrast, samo tastatura, Orca, skaliranje, miran režim). Moderni sistemi dodaju tri stvari koje desktop OS retko ima ugrađene, sve moguće bez mreže:
- **Živi titlovi svuda**: svaki zvuk koji računar pušta (video, poziv u Sastanku, Dijana) dobija titlove na ekranu, napravljene na samom uređaju sa whisper.cpp (MIT) ili Vosk (Apache 2.0); prvo srpski i engleski.
- **Pristup prekidačem** (Switch Access): jedno ili dva dugmeta (veliki USB prekidač, taster, dugme na gejmpedu) prelaze ekran red po red, za ljude koji ne mogu da koriste miš ili tastaturu.
- **Pokazivač glavom**: veb kamera prati glavu i pomera pokazivač; osmeh, podignute obrve ili zadržavanje klikće; koristi MediaPipe tačke lica (Apache 2.0), slika nikad ne napušta računar.

*Inspirisano: Android Live Caption (Google, 2019), Android Switch Access (Google, 2014), macOS Head Pointer (Apple, 2019), Project Gameface (Google, 2023).*

## Šta namerno ne kopiramo

- **Oblak kao računar** (Anywhere OS, Windows 365): NBPOS mora potpuno da radi bez mreže; udaljeni pristup je do *tvog* računara.
- **Onlajn nalog za lokalne stvari** (HexOS lokalna prijava): nikad, ni za šta u tvojoj mreži.
- **Tokeni, kripto, reklame** (Friend OS token): ne.
- **Skrivena složenost iza lepog lica**: kad NBPOS sakrije detalje (Kućni server, Recept), plan se uvek prvo pokaže rečenicama, a detalji su na jedan klik *Više*.

## Koraci kodiranja 355 do 360

| Korak | Šta | Gradi na | Procena |
| --- | --- | --- | --- |
| 355 | **Prozor u moj Neo**: sto poslat pregledaču (WebSocket + TLS, kod za uparivanje, prvo kućna mreža, spisak u Bravi, traka „gleda se sa”); **Neo u kartici**, živi demo sto (WebAssembly) u README-u | Neo Kit crtanje, Brava, uparivanje iz Razgovora | 2 čovek-meseca |
| 356 | **Kućni server** u Podešavanjima i Ormaru: preslikani skup, deljenja kao `NAS:`, Jellyfin, kopije kuće; **Kopija kod druga** kao cilj Vremeplova | Vremeplov, `p9fs`, SMB, Syncthing | 2 čovek-meseca |
| 357 | **Gosti** u Linux kutiji: potpisana polica slika, KVM prozor, `GOST:` preko 9P-a, `GUEST` u Neo DOS-u, link sa strane Klasici i iz dečjeg muzeja | Linux kutija, `p9fs`, Riznica | 1,5 čovek-mesec |
| 358 | **Čuvar sistema** (ponovo pokreće pale drajvere i servise, obične reči u Traci), **zamena bez restarta** za Neo servise u Obnovi, **Neo recept** (`RECIPE SAVE`/`RECIPE APPLY`) | Servisi Tvrđave, Obnova, plan instalera | 2,5 čovek-meseca |
| 359 | **Boje poverenja** u svakoj naslovnoj liniji i temi, dijalozi lozinke i Brave koje crta samo sistem, **kartica dozvola** pre prvog pokretanja | Brava, sposobnosti Tvrđave, teme | 1,5 čovek-mesec |
| 360 | **Živi titlovi**, **pristup prekidačem**, **pokazivač glavom**; poglavlje pomoći; planirani demo HTML *Moderne ideje* i video (renderuju se na sledećoj prekretnici, po pravilu za render) | Pristupačnost, koraci 150 do 159 | 2 čovek-meseca |

Ukupno oko **11,5 čovek-meseci**. Ovo je dopuna plana; ukupna procena specifikacije od 5 350 čovek-meseci se ne menja do sledećeg pregleda procene.

**Demo i video (planirano, još nije renderovano):** jedna HTML strana *Moderne ideje* (EN *Modern ideas*) koja pokazuje Boje poverenja na prozorima, karticu dozvola, policu Gostiju i podešavanje Kućnog servera; jedan kratak video na srpskom i engleskom kad koraci 355 do 360 dobiju kod.

## Izvori (pročitano 29. novembra 2026)

- FlowOS: [github.com/Flow-Works/FlowOS](https://github.com/Flow-Works/FlowOS)
- Friend OS: [Wikipedia](https://en.wikipedia.org/wiki/Friend_(operating_system))
- „Anywhere OS”: [Forrester, The Anywhere Operating System (2022)](https://www.forrester.com/blogs/the-anywhere-operating-system/)
- HexOS: [TrueNAS, Powered by TrueNAS sa HexOS-om (2024)](https://truenas.com/blog/powered-by-truenas-hexos), [NASCompares, stanje sredinom 2026](https://nascompares.com/news/is-hexos-in-trouble-mid-2026-update/), [NASCompares, ažuriranje novembar 2026](https://nascompares.com/2026/11/16/hexos-gets-big-nas-software-updates-is-it-worth-299-yet/)
- AnyVM: [github.com/anyvm-org/anyvm](https://github.com/anyvm-org/anyvm)
- Redox OS: Phoronix mesečni izveštaji 2026 ([januar](https://phoronix.com/news/redox-os-january-2026), [februar](https://phoronix.com/news/redox-os-february), [april](https://phoronix.com/news/redox-os-april-2026), [jun](https://www.phoronix.com/news/Redox-OS-June-2026), [avgust](https://phoronix.com/news/Redox-OS-August-2026))
- Theseus OS: [rad sa OSDI 2020](https://usenix.org/conference/osdi20/presentation/boos), [Theseus knjiga](https://www.theseus-os.com/Theseus/book/)
- Fuchsia: [beleške izdanja F30](https://fuchsia.dev/whats-new/release-notes/f30), [F31](https://fuchsia.dev/whats-new/release-notes/f31), [komponente](https://fuchsia.dev/fuchsia-src/get-started/learn/intro/components)
- Qubes OS, NixOS, MINIX 3 i funkcije pristupačnosti: iz njihove javne dokumentacije; godine kako se obično navode, za ponovnu proveru pre strane kredita za 1.0.
