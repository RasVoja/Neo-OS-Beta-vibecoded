# Put do 1.0: svi koraci po redu važnosti

[English](ROADMAP-1.0.md) · **Srpski** · Plan, 29. novembar 2026.

Vlasnik je tražio (29. novembra 2026): *„Prioritizuj i primeni sve navedene inspiracije OS-a u roadmapu.”* Od 18. novembra 2026. na mnogo strana isplanirano je više od 230 koraka kodiranja (138 do 443), svaki iz jedne inspiracije. Ova strana ih stavlja u **jedan redosled rada** za Neo Boing Platinum OS Lite 1.0, sa procenom u čovek-mesecima (č-m) i stanjem za svaku grupu. Spiskovi koraka na drugim stranama ostaju kakvi jesu; ova strana samo kaže **šta ide prvo**.

Sve u grupama 1 do 5 je **[lite]**: softver za obične x86_64 i ARM računare, bez Neo hardvera. Grupa 6 je odvojena.

## Gde smo

```
Urađeni koraci kodiranja:  138 od 443 planiranih   [##################----------------------------------]  36 %
Urađen posao:              oko 45,1 č-m od procene od 5 350 č-m za 1.0   [#---------]  0,84 %
```

Korak 138 (Restart) je gotov (PR #121); koraci 139 do 147 slede u istoj seriji. Po želji vlasnika **ICE Look ide napred**: koraci 148 i 149 (jednostavan izbor izgleda, pa ICE Look kao prvi izgled u njemu) dolaze odmah posle te serije, mnogo pre uređivača tema.

## Redosled rada

Pravilo za redosled: **prvo ono što smeta testiranju na vlasnikovom računaru** (AMD Threadripper PRO 3945WX, ASUS WRX80, 64 GB, Intel Arc B580, 1920 x 1080), **zatim ono što traži prvi ISO sa stolom, Dijanom i osnovnim programima**, zatim čuvanje podataka i pomoć, zatim izgledi, pa napredne i moderne ideje. Korak iz kasnije grupe može ranije kad je mali i kad ga nešto iz ranije grupe traži.

| # | Grupa | Koraci | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 1 | Testiranje na Threadripper-u i Arc B580, i rani ICE Look | 138 do 149, 438, 442, 298 do 303, 331, 333 do 336, 339 do 344 | 83,3 č-m | 138 gotov, ostalo planirano |
| 2 | ISO prekretnica: sto, Dijana, osnovni programi, tutorijal pri prvom paljenju | 150 do 159, 168 do 173, 194 do 197, 206 do 209, 222 do 232, 366 do 369, 372 do 374, 443, 696 | 64,7 č-m | sto, Dijana na Traci i njena Kanta su gotovi (koraci 1 do 137); ostalo planirano |
| 3 | Čuvanje podataka: bekap, podešavanja, Obnova, snimanje stanja i Podešavanja, pomoć uvek sveža | 277 do 280, 361 do 365, 697 do 699 | 23,3 č-m | `ENV:` i `ENVARC:` u Neo DOS-u gotovi (koraci 134 do 136); ostalo planirano |
| 4 | Teme i skinovi (sada mali preview; demoi i videi na prekretnicama) | 267, 285, 304 do 309, 312, 316 do 324, 328, 370 do 371, 376 do 381, 439 do 441 | 23 č-m | planirano |
| 5 | Napredne ideje i moderne inspiracije | ostali [lite] koraci, spisak ispod | 372 č-m | planirano |
| 6 | Nije za 1.0 ili je konceptni hardver, odvojeno | nema | ne broji se | samo ideje |
| | **Grupe 1 do 5** | | **oko 566,3 č-m** | |

Koraci dodati posle 30. novembra 2026 (na primer Roots 382 do 388, Osternostalgie, Neo Zen 390 do 396, Grim Reaper 490 do 494, CPU profili 495 do 503 u [CPU-PROFILES.sr.md](CPU-PROFILES.sr.md), Prva pomoć 504 do 507 u [RECOVERY.sr.md](RECOVERY.sr.md), brži boot i ekran pri paljenju 444 do 447) svrstani su u grupe po istom pravilu i opisani u [PROGRESS.md](PROGRESS.md); ovde nisu ponovo nabrojani. Brojevi 438 do 443 su ranije bili 382 do 387 i promenjeni su da se ne sudaraju sa Roots-om.

Ovo su procene, ne izmeren rad. To su samo planirani koraci; procena od 5 350 č-m za 1.0 sadrži i osnovni sistem (prelazak na Genode na seL4, drajvere, Linux kutiju, prevode, testove). Koraci 355 do 443 još nisu dodati u 5 350 č-m.

### Grupa 1: šta smeta testiranju na vlasnikovom računaru

Vlasnik svaki ISO testira na Threadripper-u sa Arc B580. Sve što otežava testiranje (nema restarta bez dugmeta za struju, prozori ne mogu da se razvuku, ne može da se sačuva ono što je na ekranu, nema zvuka, pogrešna veličina ekrana, disk na koji ne može da se piše) ide prvo.

| Koraci | Šta | Inspirisano (platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 138 | **Restart** u Neo meniju i **Ctrl+Win+Neo** (Ctrl+Amiga+Amiga) | Amiga reset Ctrl+Amiga+Amiga (Commodore, 1985) | 0,5 č-m | gotovo (PR #121) |
| 139 | **Promena veličine** povlačenjem ivice prozora, dupli klik na naslov za uvećanje | Mac OS kutija za uvećanje (Apple, 1987); ivice u Windows-u 95 (1995) | 0,5 č-m | urađeno (2. decembar 2026) |
| 140 | **`GRAB:`**, snimač ekrana, čuva u `TEMP:` i na FAT32 ili NTFS stikove | Amiga programi za snimanje ekrana (1980-te, treba proveriti) | 0,5 č-m | urađeno kao koraci 520 do 525 (`GRAB`, `RECORD`; FAT32 i NTFS stikovi su korak 526) |
| 141 | **`TEMP:` se sam čisti** pri startu i kad ponestane mesta | AmigaOS `T:` u `RAM:` (1985) | 0,3 č-m | urađeno kao koraci 523 do 525 (`TEMP:`, `TEMPHOURS`) |
| 142 | **Tutorijal** pri prvom paljenju iz menija Pomoć (prvi deo koraka 366) | Mac OS Guided Tour (Apple, 1980-te), AmigaGuide (1992) | 0,5 č-m | urađeno (3. decembar 2026): pet strana, Pomoć, Neo meni, `TOUR` |
| 143 | **Pokazivač** beli sa crnom ivicom (prvi deo koraka 370 i 371) | Amiga Workbench uređivač pokazivača (1985) | 0,3 č-m | urađeno (3. decembar 2026) |
| 144 | Ekran **Guru Meditation**: pad kaže šta se desilo, sa kodom i mirnim putem nazad | Amiga Guru Meditation (Commodore, 1985); RISC OS prozori sa greškom (Acorn, 1987) | 0,5 č-m | prvi deo gotov (2. decembar 2026), prozor na stolu su koraci 490 do 494 |
| **490 do 494** | **Kosač (Grim Reaper) na radnom stolu** (HIGH prioritet, 2. decembar 2026): mirni prozor sa Nastavi, Ponovo, Detalji i Sačuvaj izveštaj (490), registri i povratne adrese, `GURU DETAILS`, `GURU SAVE` (491), jedna tiha napomena na Traci kad stane sistemski servis (492), poslednji Guru broj rečen jednom pri sledećem startu i srpski red na kernelovom okviru (493), stilovi Mirno, Klasično i Tiho (`GURU STYLE`, 494) | Guru Meditation (AmigaOS 1.x, 1985), Grim Reaper (AmigaOS 4.0, 2006), bomba (Mac System 1, 1984) | 4 č-m | prvi delovi urađeni (11. decembar 2026); imena funkcija iz ELF-a i ponovno pokretanje kroz Čuvara (korak 358) sledeći |
| 145 | Grey Office (NT 4.0 i 2000) i Clear Grey (MATE) kao mali preview (deo koraka 316 i 319, grupa 4) | Windows NT 4.0 (1996), MATE (2011) | 0,5 č-m | urađeno (3. decembar 2026): boje, 3D ivice, teget naslov; `SETENV look office` i `mate` |
| 146 | **Zvuk**: HDA → ALSA → PipeWire, prvi deo Sonic Weapon-a | Amiga AHI (1996), ALSA (1998), PipeWire (2017) | 1,5 č-m | prvi deo urađen (3. decembar 2026): HD Audio, put do izlaza nađen sam, `SOUND`, `SOUND TEST`; ALSA i PipeWire kasnije |
| 147 | Vidžet oblik programa (prvi deo koraka 325, grupa 5) | BeOS Replicants (1998) | 0,5 č-m | prvi deo urađen (10. decembar 2026): Prozor › Pločica ili prozor, pola veličine, pomera se, dupli klik vraća |
| **148** | **Izbor izgleda** (jednostavan, potpuno izborni, privremeni): pri startu, pre stola, mali spisak *Neo Srebro* ili *ICE Look*; izbor se čuva u `ENVARC:look`; novi izbor važi posle restarta (korak 138) ili *Ponovo pokreni sto*, kao što Linux ekran za prijavu bira radno okruženje za sledeću sesiju | Linux menadžeri prijave (GDM, LightDM meni sesije, 2000-te); Amiga Early Startup Control (Kickstart 2.0, 1990) | 0,5 č-m | **gotovo** (3. decembar 2026): Neo DOS `LOOKMENU` (i `LOOKS`, `IZGLED`), na startu kad je `ENVARC:lookmenu` uključen, Neo meni › Izgled pri startu; izgled važi odmah, `ENVARC:look` ga čuva |
| **149** | **ICE Look, rano izdanje**, prvi izgled koji izbor nudi: boje papira, mastila, trake i okvira (Q1), palete ICE 4 i ICE 8 (Q2), četvrtasti prozori sa okvirom u boji (Q4), gedžeti Pomeri, Veličina, Uspavaj i Esc u QL stilu (Q5) i stavka **RESET** (Q12, ispod). Fiksne boje stola postaju mali zapis palete, prvi komad jedinstvenog fajla teme iz koraka 224 | QL ICE (Eidersoft, 1985); QJump Pointer Environment (1986); Sinclair QL dugme za reset (1984) | 1 č-m | **gotovo** osim Neo QL fonta (korak 267): paleta, ICE boje, ICE 8 (Q2), QL gedžeti Move, Esc, Sleep, Resize (Q5), RESET kvadrat i pitanje na Traci (Q12), 3. decembar 2026 |
| **438** | **Facelifting u letu**: promeniš izgled sa Trake; sto sačuva svaki otvoren prozor, sam se odjavi i ponovo prijavi za nekoliko sekundi i vrati te tamo gde si stao, u novom izgledu. Radi za svaku kodiranu temu. Korak 148 ostaje izbor pri startu | Vraćanje sesije u GNOME-u i KDE-u (2000-te); Mac OS X Lion Resume (Apple, 2011); meni sesije na Linux ekranu za prijavu (2000-te) | 1,5 č-m | urađeno (10. decembar 2026): Izgled › Izaberi izgled..., odmah, prozori ostaju (sto se crta uživo, odjava ne treba), čuva se u ENVARC:look |
| **442** | **`AVAIL` na Amiga način**: kao AmigaDOS `AVAIL` sa kolonama CHIP i FAST, pokazuje **VRAM** (memorija grafičke kartice, današnji CHIP), **RAM** (sistemska memorija, FAST) i **DISK**, sa izbornim redom za šalu (`AVAIL FUN`: *„CHIP-a ima napretek, Guru i dalje spava”*); `MEM` zadržava GB i procente | AmigaDOS `AVAIL` (Commodore, 1985) | 0,3 č-m | **gotovo** (3. decembar 2026): VRAM sa PCI magistrale dok ne dođe Neo RTG; `AVAIL VRAM`, `AVAIL FUN` |
| **655, 656** | **Unutrašnji raspored kao na AmigaOS-u** (vlasnik, 11. decembar 2026): `C:` (komande, BOOT:bin/), `S:` (skripte: DH0:s/ pa BOOT:s/), `L:` (rukovaoci), `LIBS:`, `DEVS:`, `SYS:`, `PREFS:`, `TOOLS:`, `EXPANSION:`, kao dodele nad sistemskim volumenom; 656 sistemska `S:startup-sequence` radi prva, `STARTUP` pokazuje redosled, `STARTUP SKIP` jednom preskače tvoje skripte | raspored i ASSIGN AmigaOS 1.x do 3.x (Commodore, 1985 do 1992), Early Startup Control (AmigaOS 2.0, 1990) | 1 č-m | **urađeno (11. decembar 2026)**: `ASSIGN`, `DIR C:`, `TYPE S:startup-sequence`, `STARTUP`, Neo › Sistemske fascikle, Start skripte |
| **657** | **Secure Boot, ostatak** (vlasnik, 11. decembar 2026): potpisani Neo loader nosi SHA-256 Tvrđave i slike za pokretanje i pokreće samo ono što se slaže; Tvrđava kaže dokle je lanac stigao; `SECUREBOOT` ga pokazuje kariku po kariku | UEFI Secure Boot (2012), shim (2012), ChromeOS verified boot (2009), macOS Signed System Volume (2020) | 1 č-m | **urađeno (11. decembar 2026)**: probano u QEMU sa OVMF (ključ upisan, nije upisan, slika izmenjena posle potpisa); mereni start u TPM je korak 641 |
| **691** | **Testerski sto, privremeni debug prozor** (vlasnik, 11. decembar 2026: *„prozor sa tekstom, DOS ispis može da ostane kao komanda, ali je nepregledan”*): jedan prozor u stilu prozora *Ovaj računar* (korak 229), običan tekst koji se lista, kopira i čuva. Gore: ime i broj ISO-a (na primer S-164), build, Lite, Fortress ili Neo DOS, Secure Boot uključen ili ne, datum. Tri dugmeta: **Prijavi grešku** (kratak obrazac *Šta si radio, šta se desilo*; skuplja `BOOTLOG`, `HWCHECK`, poslednji Guru i tvoje rezultate testa u jedan tekstualni fajl na FAT32 ili exFAT stiku ili na `DH0:`, i pokazuje adresu za GitHub prijavu kao tekst i QR kod za telefon, jer pregledača još nema); **Test zadaci** (lista zadataka za ISO koji je pokrenut, ugrađena u ISO iz SR i EN test lista, na jeziku radnog stola, svaki zadatak sa *Prošlo*, *Nije prošlo*, *Preskočeno* i beleškom, čuva se u `ENVARC:tests/` pa preživi *INSTALL UPDATE*; ispod stoje zadaci ranijih ISO-a koji još nisu testirani; *Izvezi* piše rezultate kao Markdown fajl na stik, pa testerima ne treba Word); **Otvori GitHub** (adresa i QR kod; otvara pregledač kad ga bude). Gde: ikona na radnom stolu test buildova, Neo meni › Tester, padajući meni Pomoć › Testiraj ovaj ISO; Neo DOS `TESTER` ga otvara, a `TESTER LIST` ispisuje listu; `BOOTLOG` i ostale komande ostaju kakve jesu. Sakriva se prekidačem u Podešavanjima kad izađe 1.0. Srpski ugao: na srpskom radnom stolu podrazumevano srpska latinica, zaglavlje prijave na oba jezika | Ubuntu Apport (Canonical, 2007); Feedback Hub (Windows 10, Microsoft, 2015); Grim Reaper izveštaj o padu (AmigaOS 4.0, 2006) | 0,7 č-m | u planu, u narednoj rundi kodiranja |
| bez broja | Popravke iz svakog novog Threadripper izveštaja (uvek prve, u sledećoj rundi) i niti na svakom procesoru | AmigaOS Exec (1985) | 1 č-m | planirano |
| 331 | Jezgro Sonic Weapon-a: sam nalazi najbolji režim, profili Svakodnevni i Studio | AHI (1996), PipeWire (2017) | 3,5 č-m | prvi deo urađen (10. decembar 2026): najbolji režim od konvertera, SOUND STUDIO i EVERYDAY, priključci; ALSA i PipeWire kasnije |
| 333 do 336 | **Neo RTG**: jedan zapis mogućnosti, lak nativni drajver za ekran (prvo Intel Xe, za Arc B580), rezervni režimi 800 x 600, 1024 x 768, 1920 x 1080, najveće osvežavanje | CyberGraphX (Amiga, 1995), Picasso96 (Amiga, 1996) | 20 č-m | prvi delovi urađeni (10. decembar 2026): 333 GFX i zapis sa EDID-om, 334 GFX MODES i rezerve u GRUB-u, 335 GFX PROFILE sa razlozima, 336 Xe ekran samo čitanje; sledi postavljanje režima i Vulkan; 336 drugi deo (11. decembar 2026): `GFX EDID` preko kabla; 11. decembar 2026: `GFX MODE` meri osvežavanje Arc-a iz brojača slika i planira 1920 x 1080 na najbržem osvežavanju monitora (tajming iz EDID-a ili VESA CVT-RB v2); upis režima kad WRX80 potvrdi brojeve |
| 339 do 344 | **Sopstveni fajl sistem** i handleri: FAT32, exFAT, NTFS i ext4 za čitanje i pisanje, sistemski volumen samo za čitanje | Amiga FFS (1988), PFS3 (1990-te), SFS (1998), ZFS (2005), btrfs (2009) | 34 č-m | prvi delovi urađeni (10. decembar 2026): 339 CRC-32 na svakom fajlu i FSCHECK, 340 indeks imena (B-stablo); 11. decembar 2026: 341 keš diska, 343 particije i fajl sistemi prepoznati, 344 `MOUNT` i NTFS samo za čitanje (`DH1:`), uz 526 i 527 USB stikove sa FAT32 i exFAT za čitanje i pisanje; 342 prvi deo: `BOOT:` proveren prema spisku SHA-256 zbirova pri startu i sa `SYSCHECK` (potpis i A/B kopije sledeći) |
| 298 do 303 | NVMe sa redom po jezgru, DMA kroz IOMMU, Resizable BAR do Arc-a | Plan 9 (1992), BeOS (1995), io_uring (Linux, 2019) | 14 č-m | 298 prvi deo urađen (11. decembar 2026): red po procesoru, PRP liste; takođe 11. decembar 2026: 299 `io_batch` (poziv 48, mnogo zahteva u jednom pozivu) i `IOSTAT BATCH`, 300 NUMA čvorovi iz SRAT-a (`MEM NUMA`), 301 ostali NVMe imenski prostori kao diskovi samo za čitanje (`MOUNT USB0 NVME2 0`), 303 `IOSTAT`; velike stranice, memorija blizu jezgra, zstd i Resizable BAR do Arc-a sledeći; 302 prvi deo (11. decembar 2026): sličice se prave dok se QOI slika čita (prosek po kvadratu, cela slika ne staje u memoriju) i čuvaju u kešu u deljenoj memoriji, `THUMB` |
| **625** | **LAN i Wi-Fi** za ploču (vlasnik, 4. decembar 2026: obavezno, prvo x86_64, pa ARM): svaki mrežni čip pronađen i imenovan; Intel e1000 porodica radi (DHCP, ARP, ping); Intel 2,5/10 GbE, Marvell AQtion, Realtek i Wi-Fi (firmver, WPA3) u drugom delu | SANA-II (Amiga, 1992), Roadshow (Amiga, 2005), lwIP (2001) | 6 č-m | prvi deo urađen (10. decembar 2026): `NET`, `NET PING`, Neo › Mreža; drugi deo (11. decembar 2026): Intel igb i igc (I210, I211, I225, I226, I350, 82576) |

### Grupa 2: ISO prekretnica

ISO za prekretnicu ima sto (GUI), Dijanu koja na njemu živi i nekoliko osnovnih programa, i novog korisnika dočekuje tutorijalom. Sto sa prozorima, ekranima, Trakom, Dijaninim savetima i njenom Kantom je gotov (koraci 1 do 137).

| Koraci | Šta | Inspirisano (platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 222 do 228 | Neo Kit gedžeti, jedan fajl teme, Neo ikone, sličice, jedan server obaveštenja, spuštanje u ikonu | MUI (Amiga, 1993), MagicWB (1993), Enhancer (2000-te) | 11 č-m | 222 R2 prvi deo urađen (11. decembar 2026): lista sa 100 000 redova i kartice; 11. decembar 2026: 223 traka alata, traka napretka (i nepoznato vreme), pita i stubičasti grafikon; 224 fajl teme (JSON, `THEME LOAD` uživo); 225 Neo ikone (16 boja, vektorski izvor, 4 veličine, sjaj, visok kontrast); 227 server obaveštenja (`NOTIFY`, Neo › Obaveštenja); sledi 226 i 228; 226 Fioka (`DRAWER <disk:>`: ikone od samih fajlova kroz datatypes, QOI slika svoju sličicu, tekst prve redove; `DATATYPE <fajl>`); 228 ikona na radnom stolu (Prozor › Ikona na radnom stolu, `ICONIFY`, dupli klik vraća); `SSH:` čeka mrežu |
| 366 do 369 | Pomoć za ceo sistem (Uradi, Nauči, Pogledaj, Otvori), tutorijal pri prvom paljenju, *Ako dolaziš sa…* | AmigaGuide (1992), Mac OS Balloon Help (1991) | 10 č-m | 366 prvi deo (11. decembar 2026): deset tema sa Uradi, Nauči, Pogledaj, Otvori (`HELP <tema>`, Pomoć › Pomoć za ceo sistem); 367 *Ako dolaziš sa…* (Windows, Mac, Amiga, Linux) kao poslednja strana obilaska i `TOUR FROM`; 368 (11. decembar 2026) sedam sistema (i QL i 8-bitni, konzole, retki računari) i tabele tastera `KEYS FROM <sistem>`, docs/COMING-FROM.sr.md |
| 372 do 374 | Jezik pored sata, engleski ili srpska latinica pri prvom paljenju, dvojezični Neo DOS | Amiga Locale (1992) | 5 č-m | 374 urađen (ćirilični raspored, UTF-8 u Neo DOS-u); 372 urađen (radna površina SR · EN, EN, SR ili СР, klik na sat); 373 urađen (Neo DOS na srpskom, latinicom ili ćirilicom) |
| 590 do 597 | **Ćirilični izgled *Ја волим Србију*** (vlasnik, 3. decembar 2026: odmah posle ćirilice, PR #162) | srpski ćirilični bukvari i natpisi (proveriti u PR #162) | vidi PR #162 | prvi deo urađen (4. decembar 2026): izgled (broj 6, `SETENV look srbija`), sve na ćirilici dok je uključen, paleta i tkani rub, odziv `Бре>` i ćirilične naredbe, `RECNIK` sa osam reči, `BRE`; zatim 592 i 593: tri pozadine, *Gozba*, Dijanina marama i Čika Bre na Traci; 594: traka sa ražnjem i ekran pri pokretanju sa svojim redovima; 596: `RECNIK DODAJ`, `LISTA` i reč dana; 597 prvi deo: Pomoć › Rečnik u traci menija; 595: frula, kucanje i truba, čuvar ekrana Kolo; prozor rečnika i skinovi programa dolaze kasnije |
| 150 do 159 | Pristupačnost: visok kontrast, samo tastatura, Orca preko AT-SPI2, razmera 100 do 300 posto, smanjeno kretanje | WCAG 2.0 (2008), GNOME AT-SPI (2000-te) | 8 č-m (procena ove strane) | prvi delovi urađeni (11. decembar 2026): 150 izgled visokog kontrasta (`ACCESS CONTRAST`, Win+L, Izgled › Izaberi izgled), 151 okvir fokusa i spisak za samo tastaturu (`ACCESS FOCUS`, `ACCESS KEYS`), 152 lepljivi tasteri na svakoj tastaturi (`ACCESS STICKY`), 153 pokazivač 2 ili 3 puta veći i smanjeno kretanje (`ACCESS POINTER`, `ACCESS MOTION`), 154 jedan panel `ACCESS` (Neo › Pristupačnost) čuvan u `ENVARC:access`; Orca, razmera i ostalo sledeće; 159 prvi deo (11. decembar 2026): `ACCESS CAPTIONS`, zvuci prikazani rečima na radnom stolu |
| 206 do 209 | Zadaci, Domar i temperatura pored sata | AmigaOS Exec (1985), BeOS Deskbar (1996), RISC OS iconbar (1987) | 4 č-m | **prvi delovi urađeni (11. decembar 2026)**: 206 `TASKS` sa vremenom procesora i udelom, `RUN prog &`, `BREAK`, `PAUSE`, `RESUME`; 207 Domar (Neo › Domar, `CARETAKER`): zadaci po grupama, Stani ili Dalje, X, *Zašto?*; 208 `SENSORS` (AMD Zen Tctl i CCD, Intel senzor paketa); 209 stepeni na Baru, u boji, poslednji sat, Dijana se hladi lepezom; ACPI termalne zone i ventilatori kroz Genode |
| 229 do 232 | Instalater sa planom rečima i poništavanjem, ponuda drajvera i firmvera | Haiku Installer (2000-te), fwupd (2015) | 10 č-m | prvi delovi urađeni (11. decembar 2026): 229 `HWCHECK` (Ovaj računar), 230 `PART` (čita GPT i MBR), 231 `INSTALL PLAN` (proba sa zapisom za vraćanje), 232 `DRIVERS` (ponude, *Pošalji ovaj spisak*); deo koji piše urađen (11. decembar 2026, koraci 674 do 683): `INSTALL DO <disk>` (Neo particija, `\EFI\neo\`, UEFI stavka prva), DH0: na Neo particiji (`neo.root`), Neo loader pokreće instalirani Neo i nudi Windows, `INSTALL CHECK`, `INSTALL UNDO`, `DUALBOOT LIST`, `DUALBOOT WINDOWS`, `DUALBOOT FIRST`; provereno samo u QEMU; takođe 11. decembar 2026, koraci 684 do 688: SATA diskovi (AHCI, samo čitanje, cilj instalacije), `INSTALL DO WHOLE <disk>` (samo prazan disk), `DUALBOOT KEEP ON` (Neo opet prvi posle Windows update-a), `INSTALL UPDATE <disk>` (noviji stik osvežava instalirani Neo u mestu, tvoji fajlovi ostaju) |
| **673** | **Dual boot sa Windowsom i Linuxom, bez F11** (vlasnik, 11. decembar 2026, za 1.0): stavke Windows i Linux u Neo GRUB meniju, `DUALBOOT` i `DUALBOOT SCRIPT` za Windows (`bcdedit`: Neo u Windows boot meniju kad je Secure Boot isključen, u firmverovom spisku sa *Restartuj u Neo* kad je uključen); vidi [INSTALLER.sr.md](INSTALLER.sr.md) | EasyBCD (2006), bcdedit (Windows Vista, 2007), Boot Camp (2006), rEFInd (2012) | 1,5 č-m | prvi deo urađen (11. decembar 2026); **još nije provereno na pravom računaru sa Windowsom 10 ili 11**; puna podrška (Neo ostaje prvi posle Windows ažuriranja, popravka jednim klikom) na kraju 1.0 |
| 168 do 173 | Prvi svakodnevni programi preko Flatpak-a, sa pravilima Brave | Flatpak (2015) | 8 č-m | planirano |
| **443** | **Merač** sa istim trakama VRAM, RAM i DISK, i animiranom **munjom** koja raste sa opterećenjem procesora i grafičke kartice (mirna slika kad je uključeno *Smanjeno kretanje*) | MUI animirane slike i merači (Amiga, 1990-te, treba proveriti); merač memorije u Workbench-u (Amiga, 1985) | 0,7 č-m | urađeno (11. decembar 2026): trake VRAM i DISK, munja |
| 194 do 197 | Pero u tri režima, izvoz u HTML, PDF, EPUB | Dreamweaver (1997), YAM uređivač (Amiga, 1995) | 8 č-m | planirano |
| **696** | **Mek izgled za ceo sistem** (vlasnik, 11. decembar 2026: *"GUI deluje malo grubo za savremene standarde"*): `neo-ui.library` crta svaki prozor, upitnik, meni, iskačući prozor Trake i prozor Neo DOS-a istim mekim okvirom: **zaobljeni uglovi** (poluprečnik daje tema: 8 px u Neo Silver, 0 px u ICE izgledu i drugim četvrtastim izgledima, K11), ivice i tekst bez nazubljenja, meka senka ispod prozora, tanka svetla unutrašnja ivica umesto grubog reljefa, zaobljena dugmad i polja. **MUI podešavanja okvira i dugmadi** (vrsta okvira, oblik dugmeta, razmak, pozadine E18) stoje u fajlu teme i važe za **svaki prozor i svaki program**, ne samo u meniju. Prati razmeru (korak 155) i radi na GPU klasi 0 na framebufferu; uglovi efekta E14 ([EYE-CANDY.sr.md](EYE-CANDY.sr.md), prvi put kodirani u koraku 428 za radni sto) prelaze u `neo-ui.library` i postaju podrazumevani za sve. Prekidač **Četvrtasto i oštro** čuva stari izgled za one koji ga vole. Podešavanja › Izgled › Uglovi i senke (padajući meni Podešavanja › Izgled › Uglovi i senke); Neo DOS `LOOK SOFT 0` do `3`. Srpski ugao: latinica i ćirilica se jednako proveravaju u mekim okvirima, a *Ја волим Србију* (590 do 597) dobija svoj poluprečnik; vidi [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md) K41 | MUI podešavanja okvira i slika (Stefan Stuntz, Amiga, 1993); Aqua (Mac OS X, 2001); KDE Plasma 5 Breeze (KDE, 2014); zaobljeni uglovi u Windows 11 (Microsoft, 2021); libadwaita (GNOME 42, 2022) | 1,5 č-m | planirano za 1.0, posle koraka 224 (jedan fajl teme) |

### Grupa 3: čuvanje podataka, i pomoć uvek sveža

| Koraci | Šta | Inspirisano (platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 361 do 365 | **Bekap** (DeLorean; ime se preispituje): jedan fajl, vraćanje sa slikom prošlosti, particija za spas | Apple Time Machine (2007), Amiga programi za bekap (treba proveriti) | 12 č-m | planirano; prvi delovi (11. decembar 2026): 361 `BACKUP <disk:>` (jedan `.timetrip` tar sa manifestom i CRC-32), 362 `RESTORE` (šta se menja, datum kao druga potvrda, povratna karta) |
| 277 do 278 | `ENV:` i `ENVARC:` po programu sa deset verzija i bekapom | AmigaOS `ENV:`/`ENVARC:` (1990) | 3 č-m | deo u Neo DOS-u gotov (134 do 136); 11. decembar 2026: 277 deset verzija svakog sačuvanog podešavanja (`ENVARC VERSIONS`), 278 `ENVARC RESTORE <ime> <n>` |
| 279 do 280 | Obnova sa jednim dugmetom i diferencijalna ažuriranja | Grunch (MorphOS, oko 2012) | 5 č-m | planirano |
| 697 | **Restart sa snimanjem stanja, i tri prsta** (vlasnik, 12. decembar 2026): običan **Restart** (Neo meni, Neo DOS `RESTART`) i **tri prsta** (Ctrl+Alt+Del, i Amigin meki reset Shift+Alt+Alt) rade isto: meki reset OS-a (topli restart iz koraka 616, ne restart celog PC-ja) koji prvo **snima stanje na disk**: `ENV:` u `ENVARC:`, spisak otvorenih programa sa prozorima, mestima i ekranima, svaki otvoren dokument (nesačuvane izmene kao kopija za oporavak pored njega, nikad preko originala), pa tek onda reset OS-a; pri sledećem startu Neo sve vraća (*Nastavljaš gde si stao: 4 programa, 6 dokumenata*). Tri prsta moraju da se **drže oko 2 sekunde**, uz malo odbrojavanje na ekranu, pa slučajan pokret ruke ne radi ništa. **Redosled (vlasnik, 12. decembar 2026):** tri prsta i Restart ne pozivaju restart direktno; prvo **pošalju zahtev za snimanje stanja**, i tek kad snimanje **javi da je uspelo** izazovu reset OS-a. Tako je sigurnije i ne čeka se dugo (najviše nekoliko sekundi, uz traku); ako snimanje ne uspe ili traje predugo, Neo to kaže i pita *Snimi ponovo*, *Ipak restartuj* ili *Otkaži*, pa se ništa ne gubi iznenada. Programi učestvuju kroz jednu poruku u `neo-ui.library` (*sačuvaj stanje*, *vrati ga*); program koji ne odgovori na vreme ide na spisak i čuvaju se samo njegovi dokumenti. Vlasnik posle testa S-164: *„prijatno sam iznenađen koliko je brzo, deluje skoro kao RAD: disk”*. Piše u `DH0:state/`. **Tvrdi reset** (pun reset PC-ja kroz BIOS) ostaje kao izlaz u nuždi (*bail out*): tasterima levi Shift + desni Shift + Esc i kao skrivena opcija u Naprednim podešavanjima (korak 699); ne snima ništa, jer je za zamrznut PC. Podešavanja › Start i restart (padajući meni Podešavanja › Start i restart); Neo DOS `STATE SAVE`, `STATE SHOW`, `STATE FORGET`. Srpski ugao: srpska Pomoć kaže jasno, *Tri prsta više ne briše posao* | Ctrl+Alt+Del (IBM PC, David Bradley, 1981); Ctrl+Amiga+Amiga (Amiga 1000, 1985); Resume (Mac OS X Lion, 2011); ponovno pokretanje programa posle prijave (Windows 10, 2017); brzo pokretanje u Windows 8 (2012) | 1,5 č-m | planirano za 1.0, posle diska u koji se piše (NVMe gotov, USB 526 do 531) |
| 698 | **Automatski snimak stanja na svakih 5 minuta** (vlasnik, 12. decembar 2026): isto snimanje stanja kao u koraku 697 radi tiho na svakih 5 minuta (samo ono što se promenilo, niskim prioritetom, nikad dok igra ili video preko celog ekrana traže disk), pa posle **nestanka struje** Neo kreće tamo gde si bio pre oko 5 minuta. Slogan: ***„U slučaju nestanka struje ste 5 minuta nazad gde ste stali.”*** Čuvaju se dva snimka naizmenično, pa nestanak struje usred pisanja nikad ne kvari oba; svaki ima kontrolni zbir. Posle nestanka struje prvi ekran kaže šta se vratilo i od kada, uz izbor *Počni čisto*. Razmak je podešavanje (1, 5, 15 minuta, isključeno; podrazumevano 5); laptop na bateriji ga produžava. Podešavanja › Start i restart › Automatski snimak; Neo DOS `STATE AUTO 5`, `STATE AUTO OFF`. Srpski ugao: restrikcije struje u Srbiji 1990-ih, kad je svako naučio da pritisne Sačuvaj dvaput | Word AutoRecover (Microsoft Word 97, 1997); Vim swap fajl (1991); Resume (Mac OS X Lion, 2011); hibernacija (Windows 2000, 2000) | 1 č-m | planirano za 1.0, uz korak 697 |
| 699 | **Jedna Podešavanja i jedna Napredna podešavanja** (vlasnik rekao „Da” 12. decembra 2026): **Podešavanja** (Prefs) su jedan grafički prozor sa svakodnevnim izborima po kategorijama (izgled, zvuk, mreža, jezik, profil korisnika, efekti Isključeno / Mirno / Puno); **Napredna podešavanja** (Advanced Prefs) drže sve ostalo: `ENVARC:` i deset verzija svakog podešavanja (277, 278), **RAD: u memoriji kao eksperiment** (više nije glavni način čuvanja rada, to su sada koraci 697 i 698), **tvrdi reset**, pun reset PC-ja kroz BIOS (skrivena opcija; ranije *Ponovo (BIOS)* u Neo meniju; tasteri sa Esc iz koraka 697 ostaju), režime po GPU klasi, prekidač za topli restart (616). Oba prozora imaju **istu pretragu** (ukucaš *zvuk* ili *sound* i oba pokažu mesto). Meniji ostaju kratki: **5 do 7 stavki po meniju**, samo radnje i brza prebacivanja; svaki izbor živi u Podešavanjima. Neo meni › Podešavanja, padajući meni Podešavanja › Podešavanja i Podešavanja › Napredna podešavanja; Neo DOS `PREFS`, `PREFS ADVANCED`, `PREFS FIND <reč>`. Srpski ugao: oba prozora se čitaju isto na latinici i ćirilici, a pretraga nalazi podešavanje po srpskom ili engleskom imenu | Amiga fioka Prefs (Workbench 2.0, 1990); System Preferences (Mac OS X, 2001); KDE System Settings sa pretragom (KDE 4, 2008); `about:config` kao napredni sloj (Firefox, 2004) | 0,8 č-m | planirano za 1.0, zajedno sa korakom 224 (jedan fajl teme) |
| uvek | Pomoć, tutorijal i *Ako dolaziš sa…* ažuriraju se sa svakom promenom (pravilo vlasnika, 29. novembar 2026) | | u svakom koraku | pravilo |

### Grupa 4: teme i skinovi

Sada mali preview; HTML demoi i videi samo na prekretnicama.

| Koraci | Šta | Inspirisano (platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 267, 285 | Ostatak **ICE Look-a** (šare Q3, slobodne stavke Q6, ICE sto Q7, font Neo QL Q8, pokazivač Q9, zvuci Q10, tasteri Q11; rano izdanje je korak 149), SymbOS Look, pravila ICE-a u tamnoj i kontrastnoj temi | QL ICE (Eidersoft, 1985), QJump Pointer Environment (1986), SymbOS (2006) | 1,5 č-m | planirano |
| 375 | Ne koristi se: restart za ICE Look prvo planiran ovde prebačen je u korak 149 | | | prebačeno |
| 304 do 309 | Ambient, Workbench (AROS), AmigaOS 4, Zlatni ormarić, GEOS, Spectrum | MorphOS, AmigaOS 3.1 (1994), AmigaOS 4.1 (2008), Neo Geo (1990), GEOS (1986), ZX Spectrum 128 (1986) | 5 č-m | planirano |
| 316 do 324 | Grey Office, Glass, Retro Window, Clear Grey, Soft Dock, Frost, GEM, MiNT, Press Desk | Windows NT 4.0 (1996), Vista (2007), MATE (2011), Zorin OS (2009), Deepin (2015), Atari GEM (1985), Calamus (1987) | 6 č-m | planirano (145 je preview) |
| 312, 328 | Skinovi CD plejera (Platinum, CDTV, CD32, 3DO) i muzičkog vidžeta | 3DO (1993), CDTV (1991), Winamp (1997) | 2 č-m | planirano |
| 370 do 371 | Pokazivač po temi, 1x, 2x, 3x, uređivač | Amiga uređivač pokazivača (1985) | 2 č-m | planirano (143 je prvi deo) |
| **439** | **Centrala tema**: detaljna podešavanja i prilagođavanje svakog izgleda, sa malim, jednostavnim **uređivačem tema** (boje, gedžeti) koji ima **uređivač ikona** i **uređivač piksela**; za detaljan rad zamenjuje izbor iz koraka 148 | Amiga IconEdit (Workbench, 1985); Kaleidoscope (Mac OS, 1990-te); Appearance Manager (Mac OS 8, 1997) | 3 č-m | planirano |
| **440** | **Vremeplov OS-a i konzola**: jedan klik pretvara ceo sto u izgled klasičnog sistema ili ere konzola (QL, Amiga, Atari, Mac, Neo Geo i ostali), **sve funkcije ostaju**; to je samo izgled, preko koraka 438, a bekap (korak 361) čuva izabrani izgled sa tvojim podešavanjima | Neo-ova ideja; Kaleidoscope (Mac OS, 1990-te) | 1 č-m | planirano |
| **441** | **Teme daju skinove sistemskim programima**: tema može da nosi skinove za Gramofon (prvo muzički plejer), režim diska, Merač i Digitron, i **jednu svoju muzičku vizuelizaciju** u svom stilu (QL trake papira i mastila, Amiga copper trake, zlatne varnice Neo Geo-a) | Winamp skinovi (1997); Winamp AVS (2000); MilkDrop (2001); projectM (2003) | 2,5 č-m | planirano |
| 376 do 381 | Konzolni izgledi, skinovi Arkadne sale, podrška za konzole | vidi [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md) K27 do K29 | vidi tu stranu | planirano |
| 572 do 576 | Kristal izgled DJ Nicka (uz pismenu dozvolu), izgled po programu u Centrali tema, Tačkasti izgled sa svetlećom trakom na Traci, jaje `VOODOO`, slogan dana ([ADDITIONS-REVIEW.sr.md](ADDITIONS-REVIEW.sr.md)) | Crystal tema DJ Nicka (AmigaOS 4, 2013), MUI (Amiga, 1993), Nothing Phone (1) (2022), 3dfx Voodoo (1996), reklame Commodore i Atari (1980-te) | 4 č-m | planirano |

### Grupa 5: napredne ideje i moderne inspiracije

Redosled unutar grupe: prvo ono što drugi delovi traže (Plan 9 `p9fs` pre Gostiju, Neo Kit pre Pametnog spuštanja).

| Koraci | Šta | Inspirisano (platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 355 do 360 | Prozor u moj Neo, Kućni server, Gosti, Čuvar sistema (pali drajveri se ponovo pokreću), Neo recept, Boje poverenja, kartica dozvola, titlovi uživo | Friend OS (2014), FlowOS (2020-te), HexOS (2024), AnyVM, MINIX 3 (2005), Redox (2015), Theseus (2020), NixOS (2003), Qubes OS (2012), Fuchsia (2016) | 11,5 č-m | planirano |
| 160 do 167 | `p9fs`, imenski prostori, Neo Vodoinstalater | Plan 9 (Bell Labs, 1992) | 6 č-m | planirano |
| 190 do 193 | Pametno spuštanje, Polica | NeXTSTEP Shelf (1989), RISC OS prevlačenje (1987) | 4 č-m (procena ove strane) | planirano |
| 345 do 354 | Atari ideje, p.OS sređivanje, Amithlon klasična sesija, Neo svuda | Atari TOS (1985), FreeMiNT (1998), p.OS (1990-te), Amithlon (2002), Amiga Anywhere (2000-te) | 29 č-m | planirano |
| 337 do 338 | Neo za retro PC (rani x86_64, Core 2, stariji ARM) | | 4 č-m | planirano |
| 233 do 244 | AxRT (233, AROS programi kao Neo programi, posle Linux kutije), meni pri startu, Startup Editor, Stack & Tile, most za skripte, mrežna štampa, spojene fascikle | Haiku Stack & Tile (2010), ARexx (1987), Plan 9 union mounts (1992) | 22 č-m | planirano |
| 245 do 250 | Neo DOS: `#?`, `ASSIGN`, `ASK`, `MOUNT SSH:`, `PING` | AmigaDOS (1985), MorphOS (2000-te) | 5 č-m | planirano |
| 251 do 257 | Dva veb motora, FinalBurn Neo, režim piksel arta, Gramofon Produkcija, Zaključaj fasciklu | FinalBurn Neo (2019), Deluxe Paint (1985) | 16 č-m | planirano |
| 258 do 266, 268 do 269 | Neo BASIC | SuperBASIC (QL, 1984), Toolkit II (1986), NextBASIC (2017), BASIC 65 (2020), SymbOS (2006) | 19 č-m | planirano |
| 270 do 273 | Moduli provereni pre upotrebe, grupe zadataka | OS-9 (Microware, 1979) | 6 č-m | planirano |
| 274 do 276, 281 do 284 | `NIL:`, `PIPE:`, `TCP:`, `SPEAK`, AutoTune, čuvari ekrana, vidžet vesti | AmigaDOS handleri (1985), AmRSS (Amiga), Amiga `SPEAK:` (1985) | 10 č-m | planirano |
| 286 do 291 | Video: FFV1, proksi, AV1 na Arc-u, *Pretvori u…* | Cinelerra (2002), DaVinci Resolve (2010-te), MovieShop (Amiga, 1995) | 9 č-m | planirano |
| 292 do 297 | Arkadna sala | Neo Geo (1990), 3DO (1993), CD32 (1993), EmulationStation (2012), Attract-Mode (2013) | 8 č-m | planirano |
| 310 do 311, 313 do 315 | Režim diska u Gramofonu | 3DO CD Player (1993), CDTV (1991), VLM (Jaguar CD, 1995) | 5 č-m | planirano |
| 325 do 327, 329 do 330, 332 | Režim vidžeta, multimedijalni tasteri, glasovne komande, pro zvučne kartice | BeOS Replicants (1998), Android vidžeti (2009), Apple Pro Keyboard (2000) | 11 č-m | planirano |
| 174 do 189 | Hvatač snova, programi Zajedno, Školska klupa, Vreme, Kolekcija, Spectrum kutija | mape uma, OBS (2012), Jitsi (2003), Mixxx (2001), FreeTube (2018) | 34 č-m | planirano |
| 198 do 205 | Pismo, Razgovor, živi fajlovi, prikaz razreda u Školskoj klupi | YAM (Amiga, 1995), Iris (MorphOS, 2008), WookieChat (Amiga), LocalSend (2022), Veyon | 16 č-m | planirano |
| 210 do 214 | Mapa | Organic Maps (2021), OpenStreetMap (2004) | 10 č-m | planirano |
| 215 do 221 | Montiranje ISO-a desnim klikom, traka putanje, Isečci, emulacija u prozoru | MorphOS (2000-te) | 9 č-m | planirano |
| još bez broja | Više monitora i video zidovi | | 18 č-m | planirano |
| još bez broja | AmigaOS skup funkcija (AROS sloj, Zune, Wanderer, Directory Opus 5, FS-UAE) | AmigaOS (1985 do 1994), AROS (1995) | 106 č-m | planirano |
| još bez broja | Klasični Mac izgled i softver | System 7 (Apple, 1991), Lisa (1983) | 13 č-m | planirano |
| 577 do 581 | Dan bez mreže i Papir izgled, kalendar sa zumom vremena, strana Energija u Meteru, Warp3D i MiniGL u Amiga sloju, ARM profil Neo Svuda (netestiran dok se ne javi ARM tester) ([ADDITIONS-REVIEW.sr.md](ADDITIONS-REVIEW.sr.md)) | Mudita Pure (2021), BALMUDA Phone (2021), Puma Phone (2010), Warp3D (Haage & Partner, 1998), OLPC XO (2007), Kiwix (2007), Endless OS (2016) | 10 č-m | planirano |

### Na samom kraju: zvuk i pokret za svaku temu

Po vlasnikovoj želji (3. decembar 2026) ovi koraci dolaze **posle svega ostalog na ovoj strani**. Detalji u [THEME-SOUND-MOTION.sr.md](THEME-SOUND-MOTION.sr.md).

| Koraci | Šta | Inspirisano (platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 600 do 608 | Animacije za svaku temu: sloj animacija, pa Jugonostalgija (auto koji se gura, glasanje radničkog saveta, Galaksija palete), ćirilična tema (prase koje rumeni na ražnju, Kolo), Roots (Gramofon na 33 i 45), Mesingana radionica (zupčanici, para), Retrofutura (linije skeniranja, stranice zina), Neo srebrni (Platinasta lopta), ICE Look (QL palete, Microdrive), po jedan komplet za svaku ostalu temu | Galaksija (1983), Boing Ball (Amiga, 1984), Sinclair QL (1984), steampunk (1987), Technics SL-1200 (1972) | 5,1 č-m | planirano |
| 609 do 610 | Kompleti zvukova za svaku temu i animacije koje prate muziku | AHI (Amiga, 1996), PipeWire (2017) | 2,5 č-m | **može da počne: prvi deo audio drajvera (korak 146) je urađen**, sada nije u planu |
| 611 | Pomoć SR i EN, demo kartica, video na prekretnici | | 0,3 č-m | planirano |
| 612 | **Animirane pozadine za izglede** (eye candy, vlasnikova želja od 3. decembra 2026): pozadina koja se polako pomera za svaki izgled (svetlo koje plovi u Neo Srebru, QL skeniranje u ICE-u, palma i brazde ploče u Roots-u, kolo u ćiriličnom izgledu), po GPU klasi (mirno na klasi 0 i na bateriji, profil Mirno se malo pomera), stavka menija i pull-down stavka; dolazi **poslednja, posle ostalih koraka**, po vlasnikovom pravilu | pozadine Amiga Workbench-a (1985), Windows DreamScene (2007), KDE animirane pozadine (2008) | 1,5 č-m | planirano, na kraju |
| bez broja | **Ikone sa `.info` fajlovima** (vlasnik, 11. decembar 2026: na kraj 1.0): setovi ikona, podešavanja pokretanja programa čuvana u njegovoj ikoni (tool types), i te ikone u rezervnoj kopiji | Workbench `.info` ikone i tool types (Amiga, 1985), MagicWB (1993), NewIcons (1997) | biće procenjeno | planirano, na kraj 1.0 |
| bez broja | **Disk animacije i zanimacije** (vlasnik, 11. decembar 2026: na kraj 1.0): lampica na ikoni svakog diska (zelena čitanje, narandžasta pisanje), red diska sa MB/s u Meraču (iz `IOSTAT`-a), papiri koji lete pri kopiranju, stik koji sklizne na sto i izbledi pri `DISMOUNT`-u, lupa za `FSCHECK` i `SYSCHECK`; uz Efekti › Puno: opcioni klik diskete pri pisanju (podrazumevano isključen), Dijana leži na disku dok radi, vez koji leti u *Ја волим Србију* i kaseta u Galaksija izgledu. Isključeno i *smanjen pokret*: samo lampica | Amiga lampica i zvuk diskete (1985, 1987), DiskSpeed (Amiga, 1989), Mac Finder kopiranje i izbacivanje (1984), Windows 95 papiri koji lete (1995), Galaksija kaseta (1983) | biće procenjeno | planirano, na kraj 1.0 |
| 616 | **Topli restart (kexec) i RAD: na disku** (vlasnik, 10. decembar 2026): Neo se restartuje bez BIOS-a, pa RAD: ostaje na PC-jevima koji brišu memoriju (ECC); Ponovo (BIOS) u Neo meniju, `RESTART FULL`, GRUB stavka; RAD: u DH0:radkeep/ pri gašenju kad je DH0: disk | kexec (Linux, 2005), Amigin topli reset sa RAD: (1988), Windows 8 brzo pokretanje (2012) | 0,6 č-m | gotovo u QEMU-u, PR od 10. decembra 2026; pravi PC: REAL-PC-TEST 4ai |
| 615 | **Dugme za jezik na Traci** (vlasnikov test S-154, 4. decembar 2026): jezik dobija svoje dugme na jedan klik (S·E, ENG, SRP, СРП) levo od Dijane, sat pokazuje datum; i u Neo meniju, Izgledu i meniju na desni klik | traka jezika (Windows XP, 2001), meni unosa (Mac OS X, 2001) | 0,25 č-m | gotovo, PR od 4. decembra 2026 |
| 613 | **Meni na desni klik, jedan za ceo sistem** (vlasnik, 3. decembar 2026: „unesi ih i kodiraj ih obavezno”): desni klik na radnu površinu, prozor, fajl u Ormaru, dugme na Traci ili pločicu otvara mali meni sa onim što se tu može; programi i sistemske usluge dodaju svoje stavke (Otvori, Info, Crunch, Mount, Pretvori u…, Prevedi); sa tastature taster Menu i Shift+F10. Koraci 215, 290 i 510 kače svoje stavke na njega | meniji desnog tastera na Workbench-u (Amiga, 1985), kontekstni meni (Windows 95, 1995), meni Services (NeXTSTEP, 1989) | 2 č-m | prvi deo urađen (3. decembar 2026): meni radne površine, meni prozora, taster Menu i Shift+F10; stavke iz Ormara i programa (Otvori, Info, Crunch, Prevedi) dolaze sa njima |
| 614 | **Traka menija na vrhu ekrana, kao na Amigi i Mac-u** (vlasnik, 3. decembar 2026): meniji programa koji je ispred u jednoj traci na vrhu (Neo, Datoteka, Uredi, Pogled, Prozor, Pomoć), otvaraju se klikom ili, kao na Amigi, držanjem desnog tastera; Dijanin ugao levo, sat i jezik desno u izgledima koji to žele; pull-down pravilo od 3. decembra 2026 (svaka funkcija dobija pull-down stavku) dobija svoje mesto ovde; podešavanje ostavlja samo Traku za one koji to više vole | meniji u naslovnoj traci ekrana na Workbench-u (Amiga, 1985), traka menija Macintosha (1984), GEM (Atari ST, 1985), BeOS Deskbar (1998) | 3 č-m | prvi deo urađen (3. decembar 2026): Neo, Prozor, Izgled, Pomoć gore, klik ili držanje desnog tastera, ime prednjeg prozora desno, `SETENV menubar off`; menije samih programa (Fajl, Uredi) dobijamo kad ih programi pošalju |
| 617 do 619 | **Još iz MUI 4 i MUI 5 u Neo Kit-u** (vlasnik, 10. decembar 2026: „preuzmi sve što je moguće i smisleno”): uređivanje u listi, kartice i Traka alata prevlačenjem, setovi dugmadi i strelice sortiranja (617); Lampica, kontrola za link, jedan prozor O programu (618); rad u pozadini i jedan birač boja (619); [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md) K33 do K40 | MUI 4 (MorphOS i AmigaOS 4, 2005 do 2015), MUI 5 (AmigaOS 3 i 4, 2016 do 2021), MorphOS 3.10 (2018) | 3,5 č-m | planirano, posle koraka 222 do 224 i 436 |
| 620 do 623 | **Izbor stanara u Neo meniju** (vlasnik, 10. decembar 2026: „svi stanari, neka bude mogućnost izbora u meniju”): 620 izbor stanara (Neo meni › Stanar i pull-down Podešavanja › Stanar: Dijana, Prasence mangulica, Mačka, Šimpanza, bez stanara; čuva se u `ENV:resident`; logo sistema prati izbor, korak 624); 621 **Prasence mangulica** (kovrdžavo, njuška fajlove kao tartufe, valja se u Kanti, nakostreši se pri grešci); 622 **Mačka** (spava na Traci, juri kursor, prede kad je posao gotov); 623 **Šimpanza** (nosi alat, „popravlja” stvari, za Neo DOS i Alatnicu). Sve crtamo mi, istih sedam stanja kao Dijana, svoj detalj trake napretka (PB7), isključeno uz *Mir* i *Manje pokreta* ([RESIDENTS.sr.md](RESIDENTS.sr.md)) | Clippy i Office pomoćnici (Office 97, 1997), Neko (Mac, 1989), BonziBuddy (Windows, 1999, suprotno od onoga što hoćemo: bez reklama, bez podataka), Tamagotchi (1996) | 3,5 č-m | planirano, nije kodirano |
| 624 | **Logo prati stanara** (vlasnik, 10. decembar 2026: „logo se menja zavisno od odabranog stanara, treba kodirati i slike”): za svakog stanara (Dijana, Prasence mangulica, Mačka, Šimpanza) crtamo i kodiramo komplet logoa: A, glava stanara u platinastom disku sa plavom orbitom (glava na Traci, Neo meni, O sistemu, Pomoć); C, piksel verzija 64 x 64 za ekran pri paljenju; NB monogram (favicon) ostaje isti za sve. SVG i piksel listovi u `assets/residents/<ime>/`, pravi ih skripta kao `make-dijana.py`; sistem bira komplet iz `ENV:resident`. Kad je izabrano *bez stanara*, prikazuje se NB monogram. Javni brend projekta (README, sajt, promo) ostaje Dijana | Clippy koji se menja u druge Office pomoćnike (Office 97, 1997), avatari korisnika na Mac ekranu za prijavu (Mac OS X, 2001) | 1 č-m | planirano, nije kodirano |
| 700 | **Pregledač: privatnost uključena od prvog dana** (vlasnik izabrao 12. decembra 2026): Štit po sajtu (reklame, trackeri, kolačići trećih strana, skripte; broj blokiranih na dugmetu; izuzetak po sajtu, Lock prikazuje saobraćaj), odbijanje kolačić-banera samo od sebe, čisti linkovi (bez utm/fbclid, redirect trackera i AMP-a), samo HTTPS, *Zaboravi ovaj sajt* kad se kartica zatvori. Pregledač › Privatnost (Štit, Baneri, Čisti linkovi, Samo HTTPS); desni klik na karticu › Zaboravi sajt; Win+Shift+N privatni prozor, Win+Shift+Del zaboravi sajt; Neo DOS `BROWSER SHIELD`, `BROWSER FORGET <sajt>`. Bez AI-ja, BAT-a, kripta i VPN-a preko servera kompanije. Srpski ugao: baneri se prepoznaju na srpskom (ćir/lat), regionalne filter liste za .rs sajtove (proveriti) | Brave Shields (Brave, 2019); uBlock Origin (Firefox/Chrome, 2014); Consent-O-Matic (2019); Brave cookie consent blocking (2023); Brave debouncing i de-AMP (2021-2022); HTTPS Everywhere (EFF, 2010); Brave Forgetful Browsing (2023) | 2,8 č-m | planirano za 1.0, posle koraka 251 |
| 701 | **Pregledač: kartice po želji**: uspravne kartice i kompaktni režim, gomile kartica, dve strane jedna pored druge, radni prostori kartica = Neo Projekti. Prikaz › Kartice sa strane, Prikaz › Podeli pogled, Prozor › Projekat; desni klik › Složi u gomilu | Vivaldi Tab Stacks i Tab Tiling (2016); Vivaldi Workspaces (2022); Zen Split View i Workspaces (2024); Haiku Stack & Tile (2010) | 1,8 č-m | planirano za 1.0 |
| 702 | **Pregledač: brzo biranje, brze komande, pokreti, teme**: pločice sajtova na novoj kartici, Win+K brze komande (radnja, kartica, istorija), pokreti mišem, tema Pregledača prati Neo izgled (po želji po dobu dana). Prikaz › Brzo biranje, Prikaz › Tema, Podešavanja › Pokreti. Srpski ugao: početni set eUprava, RTS, Mojeek; brze komande na srpskom i engleskom; izgledi Ja volim Srbiju i Jugonostalgija i u Pregledaču | Opera Speed Dial (Opera 9.2, 2007); Vivaldi Quick Commands (2016); Opera pokreti mišem (Opera 5, 2001, proveriti); Vivaldi Theme Schedule (2020); Zen Mods (2024) | 1,3 č-m | planirano za 1.0 |
| 703 | **Pregledač: štedljiv i čitljiv**: uspavane kartice i granice za RAM, CPU i mrežu (Domar prikazuje), Čitač sa Čitaj naglas (SPEAK), stranica ćirilicom ili latinicom jednim klikom. Kartica › Uspavaj, Prikaz › Čitač, Prikaz › Ćirilica/Latinica. Srpski ugao: ćir/lat prebacivanje je čisto srpska funkcija; Piper srpski glas u Čitaču | Vivaldi Hibernate Tabs (2016); Opera GX Control (2019); Safari Reader (Apple, 2010); slični Firefox dodaci za ćir/lat (proveriti ime i godinu) | 1,1 č-m | planirano za 1.0 |

### Grupa 6: odvojeno, ne ulazi u račun za 1.0

- **Konceptni hardver**: Neo 500, 2000 i 4000, NeoPocket, FPGA čipovi. Vizija za budućnost, nikad prepreka za OS ([CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md)).
- **AI asistent**: nijedan model iz oblaka neke kompanije nije ugrađen. Pitaj Neo dobija otvoreni model koji radi na samom računaru, isključen dok ga ne uključiš: verzija 1.2, koraci 668 do 672 ispod (vlasnik, 11. decembar 2026).
- **AxRT** za AROS programe prešao je u osnovni Lite 10. decembra 2026, korak 233 u grupi 5.
- **Verzija 1.2, u planu** (vlasnik, 10. decembar 2026): posle 1.0 i 1.1, redom iz tabele:

| Stavka | Raniji cilj |
| --- | --- |
| Promena jezika uživo u svakom otvorenom prozoru | 1.5, najkasnije 2.0 |
| Neo Studio, Cut, Broadcast (P2), strim kroz više Neo računara u kući | 1.5 |
| Neo Oživi za stare x86 i ARM računare | 1.5 |
| ReactOS kutija (eksperimentalno) | 2.0 |
| Lite na telefonima (eksperimentalno) | 2.0 |
| Izvoz iz Neo Studija za Android i iOS | 2.0 |
| VR i mešovita stvarnost kroz OpenXR i Monado, koraci 663 do 667 (vlasnik, 11. decembar 2026) | novo |
| Neo asistent: otvoreni model na tvom računaru za rad i pretragu veba, koraci 668 do 672 (vlasnik, 11. decembar 2026) | novo |
| Rukopis, radni sto za dodir, fajl humora za stanare i asembler tamo gde merenje pokaže korist, koraci 692 do 695 (vlasnik, 11. decembar 2026) | novo |

- **Igre domaće u Neou**: 1.1, koraci 566 do 571, oko 24 č-m. U 1.0 Open Games Pack (polica strategija, koraci 560 do 565) radi bez promena u Linux kutiji; 1.1 ga prenosi domaće kroz SDL na Neo Kitu ([GAMES.sr.md](GAMES.sr.md)).
- **Neo Retro i686** (32-bitni PC): samo ideja.
- **Pregledač u 1.2: tri web motora, ovim redom** (vlasnik, 10. decembar 2026, ispravljeno iste večeri). **Prvi WebKit**, kao najbrži; **drugi Gecko**, kad stranica ne izgleda dobro; **treći Chromium**, kao poslednja rezerva, a prvi izbor samo za sajtove na kojima se pokaže da najbolje prikazuje stranice (mnogi sajtovi danas se prave za Chrome). Podrazumevani pretraživač je onaj **bez AI odgovora**, nalik nekadašnjoj pretrazi: **Mojeek** (sopstveni indeks, bez AI odgovora), a **DuckDuckGo NoAI** (`noai.duckduckgo.com`) je brzi izbor u istom meniju, uz sopstveni SearXNG server kao dodatni izbor (vlasnik, 10. decembar 2026, Mojeek postao podrazumevan). Google nigde nije podrazumevan, u DeGoogled duhu sistema. Još bez broja koraka i van računa za 1.0 i 1.1; koraci 251 do 257 ostaju isti. Parola za promociju: *End of Web Wars* (Kraj ratova pregledača). Inspirisano sa: Odyssey Web Browser (MorphOS, 2008), Microsoft Edge IE režim (2021), Mojeek (2004), DuckDuckGo NoAI (2025), /e/OS (2020).
- **ARM (Raspberry Pi 5)**: ARM grana ima netestiran, nepopravljen kernel panic; ARM greške ostaju „netestirano, nepopravljeno” dok se ne javi neko ko testira na ARM-u.

### Verzija 1.1: podrška hardvera od 2000 do 2027 (koraci 635 do 654)

Vlasnik je tražio (10. decembar 2026): pregledati koja podrška hardvera još nedostaje za PC i ARM ploče, prvo za 2020 do 2027, pa za 2000 do 2020, i staviti je u plan za 1.1. Svaka stavka je proverena u [FEATURES.sr.md](FEATURES.sr.md), [STATUS.md](STATUS.md) i ovom roadmapu; ono što je već u planu nije ponovljeno (spisak ispod tabela). Samo dokumentacija, ništa nije kodirano. Ista pravila kao za korake 626 do 634: **bez novih programa** (sve živi u Podešavanjima, na Traci, u Neo DOS-u, Neo RTG-u, Sonic Weapon-u, Ormaru, Arkadi ili Linux kutiji), svaka stavka dobija ikonicu ili mesto u Neo meniju i stavku u pull-down meniju, prvo x86_64, ARM kao stub koji mora da se izgradi i ostaje „netestirano” dok se ne javi ARM tester. Teški slučajevi prvo idu kroz Linux domen drajvera, domaći Neo drajver kasnije.

#### 2020 do 2027 (koraci 635 do 647)

| Korak | Šta | Inspirisano (izvor, platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 635 | **USB4 i Thunderbolt 3, 4 i 5**: PCIe tuneli koji se uključuju u radu (NVMe kućišta, docking stanice, spoljna grafička), DisplayPort preko USB-C (Alt Mode i USB4 tuneli), pitanje *„Da li veruješ ovom uređaju?”* pre nego što novi Thunderbolt uređaj dobije pristup memoriji (kroz IOMMU), snaga punjača i porta preko UCSI; Podešavanja › Uređaji › USB i Thunderbolt (pull-down Podešavanja › Uređaji), Neo DOS `USB` | Thunderbolt (Intel i Apple, 2011); USB4 (USB-IF, 2019); bolt i boltctl (Linux, 2017) | 2,5 č-m | u planu za 1.1 |
| 636 | **Napajanje za laptopove i stone računare**: ACPI baterija, punjač, poklopac i taster za paljenje; tasteri za osvetljenje ekrana; spavanje (S3) i Modern Standby (S0ix) sa čistim buđenjem; frekvencija procesora kroz amd-pstate i Intel HWP; profili *Tiho*, *Uravnoteženo*, *Puna snaga*; ikonica baterije na Traci (samo kad baterija postoji), Podešavanja › Napajanje (pull-down Podešavanja › Napajanje), Neo DOS `POWER`; Dijana se sklupča i drema dok računar spava | power-profiles-daemon (GNOME, 2020); PowerBook Control Strip (Apple, Mac OS, 1994); amd-pstate (AMD, Linux, 2021) | 3 č-m | u planu za 1.1 |
| 637 | **Tačpedovi, ekrani na dodir i olovke**: I2C-HID precizni tačpedovi sa pokretima sa dva i tri prsta (skrol, promena radnih površina, svi prozori), ekrani sa više dodira, olovke (Wacom i USI 2.0) sa pritiskom u NeoPhoto-u; Podešavanja › Miš i tačped (pull-down Podešavanja › Miš i tačped) | libinput (Linux, 2014); Windows Precision Touchpad (Microsoft, 2013); Wacom table na Amigi (1990-e) | 2 č-m | u planu za 1.1 |
| 638 | **Zvuk na novim laptopovima**: Intel Sound Open Firmware DSP sa SoundWire kodecima (većina Intel laptopova od 2020) i AMD ACP mikrofoni, kroz Linux domen drajvera u Sonic Weapon; Podešavanja › Zvuk već ima mesto (pull-down Podešavanja › Zvuk) | Sound Open Firmware (Intel i Linux Foundation, 2018); AHI drajveri po kartici (Amiga, 1996) | 1,5 č-m | u planu za 1.1 |
| 639 | **Kamere**: USB veb-kamere (UVC, i starije od 2005) i ugrađene MIPI kamere novih laptopova (Intel IPU6 i IPU7 kroz libcamera); mala tačka kamere na Traci dok je bilo koji program koristi, a slika ne napušta računar dok je ne pošalješ; koriste je Razgovor, pokazivač glavom (pristupačnost) i NeoPhoto; Podešavanja › Kamera (pull-down Podešavanja › Kamera) | libcamera (Linux, 2018); USB Video Class (USB-IF, 2005); indikator kamere (Apple, macOS, 2020) | 2 č-m | u planu za 1.1 |
| 640 | **Džojpedovi na kabl**: Xbox (XInput i GIP), PlayStation DualShock 4 i DualSense (svetlo, vibracija, adaptivni okidači), Switch Pro, 8BitDo i ostali kroz SDL listu mapiranja; jedna strana za probu svakog dugmeta; drajver ispod profila džojpedova u *Podešavanja › Kontroleri za igre* (već u planu u GAMES), pull-down Arkada › Kontroleri za igre; Bluetooth džojpedovi dolaze iz koraka 627 | SDL GameControllerDB (2013); Steam Input (Valve, 2015); Amiga CD32 džojped (Commodore, 1993) | 1,5 č-m | u planu za 1.1 |
| 641 | **Sigurnosni čipovi**: TPM 2.0 (mereni start, ključevi Trezora čuvani u čipu), čitači otiska prsta kroz libfprint za prijavu i Trezor, FIDO2 sigurnosni ključevi (klasa YubiKey) za prijavu; Podešavanja › Bezbednost (pull-down Podešavanja › Bezbednost) | TPM 2.0 (Trusted Computing Group, 2014); libfprint (freedesktop.org, 2007); FIDO2 (FIDO Alliance, 2018) | 2 č-m | u planu za 1.1 |
| 642 | **NPU, samo lokalno i podrazumevano isključen**: neuronske jedinice novih procesora (Intel AI Boost od Meteor Lake-a, 2023; AMD XDNA i XDNA 2 u Ryzen AI, 2023 do 2024) kroz njihove otvorene Linux drajvere, samo na računaru za prevodilac (LibreTranslate i Argos), kucanje glasom i čišćenje slika, uz procesor ili grafičku kartu kao rezervu; ništa ne ide u oblak; Podešavanja › Procesor pokazuje NPU (pull-down Podešavanja › Procesor) | OpenVINO (Intel, 2018); Neural Engine (Apple, iPhone, 2017); Argos Translate (2020) | 2 č-m | u planu za 1.1 |
| 643 | **Porodica Raspberry Pi 5 kao cela ploča** (ARM): RP1 čip (Ethernet, USB, GPIO), V3D 7 grafika kroz Mesa v3dv (Vulkan), NVMe na PCIe konektoru (HAT-ovi), start sa microSD-a, ventilator i taster za paljenje; Pi 5 (2023, 2 do 16 GB), Pi 500 (2024), Compute Module 5 (2024); Podešavanja › Ovaj računar pokazuje ploču; netestirano dok se ne javi ARM tester | Raspberry Pi OS (Raspberry Pi, 2012); AmigaOS 4 podrška za ploču Sam440 (ACube, 2008) | 3 č-m | u planu za 1.1, ARM netestirano |
| 644 | **Drugi ARM računari** (ARM): RK3588 ploče (Orange Pi 5, Radxa ROCK 5, 2022 do 2023) sa otvorenim Mali G610 drajverom Panthor; ARM računari koji startuju standardno (UEFI i ACPI, Arm SystemReady): Ampere Altra radne stanice i, eksperimentalno, Snapdragon X laptopovi (2024); netestirano dok se ne javi ARM tester | Armbian (2013); Arm SystemReady (Arm, 2020); Panthor (Collabora, Linux, 2024) | 3 č-m | u planu za 1.1, ARM netestirano |
| 645 | **Zdravlje memorije i ploče**: izveštaj ECC memorije (ispravljene i neispravljene greške, koji modul, za WRX80 sa ECC RDIMM-ovima), moduli memorije pročitani iz SPD-a (DDR4, DDR5, brzina, tajminzi), krive ventilatora na pločama koje to dozvoljavaju, svetla ploče i tastature kroz servis po uzoru na OpenRGB (jedna boja po izgledu, podrazumevano isključeno); prikazuje Domar, Podešavanja › Ovaj računar (pull-down Podešavanja › Ovaj računar), Neo DOS `MEM ECC` | EDAC (Linux, 2006); CPU-Z (2000); lm-sensors fancontrol (Linux, 1998); OpenRGB (2019) | 2 č-m | u planu za 1.1 |
| 646 | **Čitači kartica i zalemljena memorija**: čitači SD i microSD kartica (PCI SDHCI, Realtek i Genesys čitači, USB čitači), SD Express (2018), eMMC i UFS u lakim laptopovima i pločama; kartica se pojavi kao ikonica na radnoj površini kao svaki disk | SD kartica (SanDisk, Panasonic i Toshiba, 1999); CF slot Amige 600 i 1200 (PCMCIA, Commodore, 1992) | 1,5 č-m | u planu za 1.1 |
| 647 | **Skeneri bez drajvera**: mrežni i USB skeneri koji govore eSCL (AirScan) ili WSD, pronađeni sami; Fajl › Skeniraj u NeoPhoto-u i Peru, slika ide u Dokumente; SANE kao opcioni paket za starije skenere | sane-airscan (Linux, 2020); SANE (1996); Image Capture (Apple, Mac OS X, 2002) | 1,5 č-m | u planu za 1.1 |

#### 2000 do 2020 (koraci 648 do 654)

| Korak | Šta | Inspirisano (izvor, platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 648 | **USB 1.1 i 2.0 kontroleri**: UHCI, OHCI i EHCI (ploče pre oko 2012), da USB tastature, miševi i fleš rade bez emulacije iz firmvera; danas sistem ima samo xHCI | Poseidon USB stek (Amiga, 2002); Linux USB (1999) | 2 č-m | u planu za 1.1 |
| 649 | **Grafika od 2010 do 2020**: Intel HD i UHD Graphics (od Sandy Bridge do Comet Lake, uključujući UHD 630 iz cilja Intel 10. generacije), AMD GCN 1 do 5 (Radeon HD 7000 do Vega, i Vega grafika u Ryzen APU-ovima) i RDNA 1 (RX 5000), NVIDIA Kepler do Turing kroz nouveau i NVK; Neo RTG profili po porodici, Vulkan gde ga Mesa ima, inače OpenGL; Podešavanja › Ekran › Profil kartice | Mesa (1993); Picasso96 (Amiga, 1996); NVK (Mesa, 2024) | 3 č-m | u planu za 1.1 |
| 650 | **Starije mrežne kartice na kabl**: Realtek RTL8139 i rani RTL8169 i RTL8168, Intel PRO/100 (e100), Broadcom NetXtreme (tg3), Atheros i Qualcomm (atl1c, alx), Marvell Yukon (sky2), NVIDIA nForce (forcedeth); isti `NET` i kutak za Wi-Fi kao u koraku 625 | SANA-II drajveri (Amiga, 1992); Linux mrežni drajveri Donalda Beckera (1990-e) | 2 č-m | u planu za 1.1 |
| 651 | **Starije Wi-Fi kartice i USB stikovi**: Intel Wireless 3945 do 9260, Atheros (ath5k, ath9k, ath10k), Broadcom (brcmfmac; kartice kojima treba firmver koji ne smemo da isporučimo traže da ga preuzmeš), Realtek USB stikovi (RTL8188, RTL8192, RTL8812); WPA2, WPA3 gde kartica može; kroz Linux kutiju za drajvere | iwlwifi (Intel, Linux, 2008); ath9k (Atheros, Linux, 2008); Miami (Amiga TCP/IP, 1997) | 2 č-m | u planu za 1.1 |
| 652 | **FireWire (IEEE 1394)**: PCI i PCIe FireWire kartice (OHCI), FireWire zvučne kartice za muzičare (Focusrite Saffire, RME Fireface, M-Audio, Echo) kroz ALSA FireWire drajvere u Sonic Weapon, DV kamere snimljene u NeoFilm, stari FireWire diskovi | FireWire (Apple, 1995); ALSA FireWire drajveri (Takashi Sakamoto, Linux, 2014); iMovie DV snimanje (Apple, 1999) | 2 č-m | u planu za 1.1 |
| 653 | **Diskete i stari izmenljivi diskovi**: USB disketne jedinice (UFI) prikazane kao `DF0:` kao na Amigi, Greaseweazle i KryoFlux čitači za ADF slike Amiga disketa i IMG slike PC disketa, Iomega Zip i LS-120 preko USB-a i ATAPI-ja | Amiga `DF0:` (Commodore, 1985); KryoFlux (2009); Greaseweazle (Keir Fraser, 2019) | 1,5 č-m | u planu za 1.1 |
| 654 | **Serijski i paralelni port**: 16550 serijski portovi, LPT port za štampač, USB serijski adapteri (FTDI, CH340, PL2303) kao `SER:` i `PAR:` kao u AmigaDOS-u; terminal u Neo DOS-u (`TERM SER:`) za Arduino, ESP32 i null-modem kabl do retro računara | AmigaDOS `SER:` i `PAR:` (Commodore, 1985); NComm (Amiga, 1990-e); HyperTerminal (Windows 95, 1995) | 1 č-m | u planu za 1.1 |
| | **Koraci 635 do 654** | | **41 č-m** | |

**Već u planu, zato nije dodato ponovo:** LAN i Wi-Fi 6, 6E i 7, 2,5 i 10 GbE (korak 625), Bluetooth 5.x (627, 628), HDR (629), najnoviji Intel i AMD procesori sa P i E jezgrima (633), Intel Arc, AMD RDNA 3 i 4 i NVIDIA (634), NVMe (298 do 303), USB 3 (xHCI) i habovi (urađeno), HDA, AC'97, USB Audio i HDMI zvuk (146, 331), USB MIDI (Sonic Weapon), visoko osvežavanje i VRR ([EYE-CANDY.sr.md](EYE-CANDY.sr.md) E32), firmver uređaja kroz fwupd (229 do 232), IDE/PATA (410), SCSI/SAS (411), optički uređaji (310), stara grafika GeForce 6 i 7, Radeon X1000 i Intel GMA (338), stari procesori i Pi 3 i 4 (337, 338).

**Namerno izostavljeno:** domaći drajveri za ISA Sound Blaster kartice (nijedna ploča nema ISA slot već dvadesetak godina; DOSBox i 86Box emuliraju SB16 i AWE32 u Arkadi, vidi [REQUIREMENTS.sr.md](REQUIREMENTS.sr.md)); 3dfx, AGP i obična PCI grafika (samo framebuffer sa starta, odlučeno 29. novembra 2026); Apple Silicon (odluka vlasnika); DisplayLink docking stanice (zatvoren drajver).

Srpski ugao: null-modem kabl iz koraka 654 može da razgovara sa replikom **Galaksije** (Voja Antonić, Jugoslavija, 1983); `DF0:` (korak 653) čita Amiga diskete koje su kružile Beogradom i Novim Sadom devedesetih; baterija i tačka kamere govore srpski latinicom i ćirilicom od prvog dana.

### Verzija 1.1: podešeno za najjače procesore i grafičke kartice (koraci 658 do 662)

Vlasnik je tražio (11. decembar 2026): *„za 1.1 optimizacija za savremene high-end AMD, Intel i ARM procesore i grafičke karte”*. Koraci 633 i 634 (kraj 1.0) čine da najnoviji čipovi **rade** i biraju pravi nivo instrukcija; koraci 658 do 662 čine da **lete**: koriste mnogo jezgara, velike keševe, široke vektorske jedinice i jake grafičke kartice onako kako su ih proizvođači zamislili. Samo dokumentacija, ništa nije kodirano. Ista pravila kao za korake 635 do 654: bez novih programa, svaka stavka dobija ikonu ili mesto u Neo meniju i stavku u padajućem meniju, prvo x86_64, ARM netestiran dok se ne javi ARM tester. Ništa ovde ne overklokuje niti prelazi granice koje je postavio firmware.

| Korak | Šta | Inspirisano (izvor, platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 658 | **Mnogo jezgara i čipleti**: raspoređivač zna oblik procesora: CCD i CCX grupe koje dele L3 keš (AMD Ryzen, Threadripper i EPYC), Intel P i E jezgra sa savetima Thread Director-a, SMT parove i NUMA čvorove (nadogradnja koraka 300). Niti jednog programa ostaju na jednom „ostrvu” keša kad mnogo razgovaraju, a raziđu se kad rade svaka za sebe; duga kompilacija ili izvoz videa dobija sva jezgra, a radni sto čuva jedno slobodno jezgro da nikad ne zastane. Podešavanja › Procesor › Jezgra prikazuje mapu (padajući meni Podešavanja › Procesor); Neo DOS `CPU MAP` | BeOS sveprisutne niti (Be, 1995); Linux scheduler domains (2004) i EEVDF (2023); Intel Thread Director (Intel i Microsoft, 2021) | 3 č-m | u planu za 1.1 |
| 659 | **Široki vektori u programima kojima trebaju**: Zgusni, filteri u NeoPhoto-u, izvoz u NeoFilm-u, efekti u Sonic Weapon-u, prevodilac i lokalni asistent (korak 668) dobijaju brze putanje za AVX2, AVX-512 i AVX10 (x86) i Neon, SVE2 i SME (ARM), birane pri startu prema onome što procesor kaže da ima (CPUID, korak 633), uvek sa običnom rezervom; sam sistem se gradi sa LTO, PGO i BOLT za svaki x86-64 nivo. O računaru › Ovaj računar kaže koje su brze putanje uključene | Clear Linux function multiversioning (Intel, 2015); LLVM BOLT (2018); SLEEF vektorska matematika (2016); verzije Amiga programa za 68881 i 68882 FPU (1980-e) | 2,5 č-m | u planu za 1.1 |
| 660 | **Najjači ARM procesori** (ARM): Cortex-X925 i A725 (2024), Neoverse V2 i V3 (Ampere, NVIDIA Grace, 2023 do 2024) i Snapdragon X (Oryon, 2024); velika i mala jezgra kroz Energy Aware Scheduling, drajver frekvencije (CPPC), SVE2 i SME iz koraka 659, velike stranice; netestirano dok se ne javi ARM tester | Energy Aware Scheduling (Arm i Linux, 2019); big.LITTLE (Arm, 2011); System76 Thelio Astra (Ampere radna stanica, 2024) | 2,5 č-m | u planu za 1.1, ARM netestiran |
| 661 | **Jake grafičke kartice do kraja**: kroz otvorene drajvere (Mesa RADV, ANV i Xe za Intel Arc, NVK, Panthor na ARM-u): Vulkan 1.4, asinhroni compute redovi, keš šejdera na disku da igra drugi put krene brzo, Resizable BAR za velike prenose (na vlasnikovoj WRX80 je već uključen), video motori za AV1, HEVC i H.264 (Vulkan Video i VA-API) u NeoFilm-u, Albumu i snimaču ekrana; dve kartice odjednom (ekran na jednoj, izvoz videa ili lokalni asistent na drugoj); GPU računanje za filtere u NeoPhoto-u i za korak 668. Podešavanja › Ekran › Profil kartice (padajući meni Podešavanja › Ekran) | Amiga Blitter koji je skidao posao sa procesora (Commodore, 1985); Mesa ACO kompajler šejdera (Valve, 2019); Vulkan Video (Khronos, 2022) | 3 č-m | u planu za 1.1 |
| 662 | **Meri, ne nagađaj**: kartica *Brzina* u Meraču pokreće kratke probe (jezgra, memorija, disk, grafika, video motor) pre i posle profila, čuva brojeve i prikazuje ih kao stubiće; Domar predlaže profil kad brojevi to kažu; toplota i granice snage se prate i sistem sam uspori pre nego što firmware mora; Neo DOS `BENCH` | SysSpeed i AIBB (Amiga, 1990-e); Phoronix Test Suite (2008) | 1 č-m | u planu za 1.1 |
| | **Koraci 658 do 662** | | **12 č-m** | |

Srpski ugao: kartica *Brzina* može, iz zabave, da pokaže *„koliko Galaksija”* vredi računar (Galaksija, Voja Antonić, Jugoslavija, 1983, Z80 na oko 3 MHz); svi nazivi u Podešavanjima i Meraču su na srpskoj latinici i ćirilici od prvog dana.

### Verzija 1.1: Pregledač, još privatnosti i prilagođavanja (koraci 704 i 705)

Vlasnik izabrao 12. decembra 2026 ([BROWSER-OPTIONS.sr.md](BROWSER-OPTIONS.sr.md)).

| Korak | Šta | Inspirisano (izvor, platforma, godina) | Otprilike | Stanje |
| --- | --- | --- | --- | --- |
| 704 | **Privatnost 1.1**: zaštita od otiska prstiju (nasumični canvas, audio, fontovi), privatni prozor kroz Tor (Tor iz Linux kutije, Win+Shift+T), kontejneri vezani za profile (posao, banka, igre), sinhronizacija šifrovana s kraja na kraj samo između tvojih Neo računara (LAN, Hive). Pregledač › Privatnost › Otisak, Datoteka › Novi Tor prozor, Prikaz › Kontejner, Podešavanja › Sinhronizacija | Brave farbling (2020); Tor Browser (2008); Brave Tor prozor (2018); Firefox Multi-Account Containers (2017); Vivaldi Sync (2017) | 4,5 č-m | planirano za 1.1 |
| 705 | **Prilagođavanje 1.1**: lanci komandi, bočni panel sa sajtovima i Neo programima (Beleške, Clips, Letter), *Zaviri u link*, video iskače u svoj prozor, snimak cele strane u Clips. Podešavanja › Lanci, Prikaz › Bočni panel; desni klik › Zaviri, Iskoči, Datoteka › Snimi celu stranu | Vivaldi Command Chains (2021); Amiga ARexx (1990); Vivaldi Web Panels (2015); Opera Sidebar (2017); Zen Glance (2024); Opera Video Pop-out (2016); Vivaldi Capture (2016) | 1,9 č-m | planirano za 1.1 |
| | **Koraci 704 i 705** | | **6,4 č-m** | |

### Verzija 1.2: VR i mešovita stvarnost (koraci 663 do 667)

Vlasnik je tražio (11. decembar 2026): *„podrška za VR i mixed reality koliko postoji open source za najkorišćenije kacige i setove; kako da postojeće aplikacije iskoriste isto?”* Odgovor je **OpenXR**, otvoreni Khronos standard, i **Monado**, otvoreni OpenXR runtime (Collabora, Boost licenca) na kom grade i Android XR, Pico i Qualcomm. Neo nosi Monado u Linux domenu drajvera i sa programima razgovara preko OpenXR-a; nijedan zatvoreni runtime (SteamVR, Meta) se ne isporučuje. Samo dokumentacija, ništa nije kodirano, ništa pre 1.2. Bez novog programa: kaciga živi u Podešavanjima, na Traci i u Neo DOS-u, a postojeći programi dobijaju VR režim.

Šta otvoreni kod danas pokriva (provereno 11. decembra 2026. prema spisku zajednice na vronlinux.org; često se menja i proverava se ponovo pre kodiranja):

| Kaciga | Otvoren put u Neo-u | Stanje danas |
| --- | --- | --- |
| Valve Index, HTC Vive, Vive Pro 2 | Monado, nativno (lighthouse praćenje) | radi dobro |
| Bigscreen Beyond 1, 2 i 2e | Monado, nativno | radi uz zakrpe kernela |
| Pimax 5K, 8K, Crystal Light | Monado, nativno | radi ili delimično, zakrpe kernela |
| Meta Quest 2, 3, 3S i Pro, Pico 4 i 4 Ultra | **WiVRn** (GPLv3) ili **ALVR** (MIT): slika se strimuje preko Wi-Fi-ja ili kabla sa računara na kacigu | radi dobro; najkorišćenije kacige danas |
| PlayStation VR2 (uz Sony PC adapter) | Monado, nativni drajver | delimično |
| Oculus Rift CV1 i Rift S | Monado sa OpenHMD-om | delimično |
| Windows Mixed Reality (HP Reverb G2, Lenovo Explorer) | drajveri zajednice | delimično ili još ne |
| Xreal i slične naočare (ekran ispred očiju) | Monado i običan dodatni ekran | radi kao ekran, praćenje delimično |
| Steam Frame (Valve, 2026) i Apple Vision Pro | otvoren put nije potvrđen | za proveru; ne obećava se |

| Korak | Šta | Inspirisano (izvor, platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 663 | **Kaciga kao uređaj**: Monado i OpenXR loader u Linux domenu drajvera; nativni drajveri za lighthouse kacige, WiVRn i ALVR za Quest i Pico preko Wi-Fi 6 i 7 (korak 625) ili kabla; podešavanje sobe (visina poda, prostor za igru, granica) jednom; ikona kacige na Traci dok je uključena; Podešavanja › VR i mešovita stvarnost (padajući meni Podešavanja › VR); Neo DOS `XR` | Monado (Collabora, 2019); OpenXR 1.0 (Khronos, 2019); OpenHMD (2013) | 3 č-m | u planu za 1.2 |
| 664 | **Tvoj radni sto u kacigi**: svaki Neo prozor može da lebdi u sobi, da se poveća kao bioskopsko platno ili zakači za zid; Traka i Neo meni prate levu ruku; miš i tastatura i dalje rade, praćenje ruku i kontroleri pokazuju i klikću; u mešovitoj stvarnosti (passthrough) prozori stoje u tvojoj pravoj sobi. Programima ne treba nikakva izmena: Neo Kit im to daje besplatno | xrdesktop (Collabora, 2019); Stardust XR (2021); SimulaVR (2017) | 4 č-m | u planu za 1.2 |
| 665 | **VR režim za programe koji od njega dobijaju**: Arkada stavlja emulator u virtuelni arkadni ormarić ili dnevnu sobu; Album i NeoFilm puštaju 180° i 360° fotografije i filmove; Mapa prikazuje teren u 3D; NeoPhoto prikazuje panorame; Neo BASIC dobija `XR` komande da deca naprave mali VR svet; Neo škola otvara 3D model Sunčevog sistema. Svako je stavka u meniju Prikaz tog programa (padajući meni Prikaz › U kacigi) | Virtuality arkadne mašine, građene na Amigi 3000 (W Industries, 1991); Bigscreen virtuelni bioskop (2016) | 4 č-m | u planu za 1.2 |
| 666 | **Igre u VR-u kroz Linux kutiju**: OpenXR igre rade u Linux kutiji, uz Proton gde treba; Steam i SteamVR samo kad ih korisnik sam instalira (kao Steam u Linux kutiji); prvo otvorene VR igre (Open Games Pack) | Proton (Valve, 2018); OpenComposite (2019, pokreće OpenVR igre na OpenXR-u) | 2 č-m | u planu za 1.2 |
| 667 | **Za programere i za udobnost**: OpenXR strana u Application SDK-u (1.1) sa malim primerom u Rust-u i u Neo BASIC-u; podešavanja udobnosti (okret u skokovima, vinjeta, sedeći režim, podsetnik za pauzu, a deca mlađa od 12 samo uz izbor roditelja, kako proizvođači savetuju); sve na srpskom i engleskom | OpenXR SDK primeri (Khronos, 2019); Godot XR tools (2020) | 1 č-m | u planu za 1.2 |
| | **Koraci 663 do 667** | | **14 č-m** | |

Kako postojeći programi to koriste (pitanje vlasnika): **bez ikakve izmene**, svaki prozor može da se prikaže u kacigi (korak 664). **Uz malu izmenu**, program dodaje VR prikaz kroz XR sloj Neo Kit-a i svoj meni Prikaz (korak 665); Application SDK pokazuje kako u nekoliko redova (korak 667). Programi iz Linux kutije razgovaraju sa Monadom direktno preko OpenXR-a.

Srpski ugao: *virtuelna Galaksija* u Arkadi, gde sedneš za računar iz 1983. u beogradskoj sobi iz osamdesetih; VR šetnja kroz čas istorije u Neo školi (Studenica, Viminacijum, Petrovaradinska tvrđava, u 3D modelima slobodnim za upotrebu); svi VR meniji na srpskoj latinici i ćirilici.

### Verzija 1.2: Neo asistent, otvoreni model na tvom računaru (koraci 668 do 672)

Vlasnik je tražio (11. decembar 2026): *„najbolji otvoreni open source AI model kao opcioni asistent za rad i web pretrage (naš, offline, ne nametnut od stranica)”*. Asistent je **Pitaj Neo**, program koji je već u planu (pomoć, glas, pretraga); on dobija otvoreni jezički model koji radi na samom računaru. **Isključen dok ga ne uključiš.** Bez naloga, bez oblaka, ništa se nikud ne šalje; radi bez interneta, a pretraga veba je poseban prekidač. Nijedan model iz oblaka neke kompanije nije ugrađen.

| Korak | Šta | Inspirisano (izvor, platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 668 | **Motor i model**: llama.cpp (MIT) sa Vulkan pozadinom, pa isti build radi na Intel Arc, AMD i NVIDIA karticama (otvoreni drajveri), na NPU-u gde postoji (korak 642), ili samo na procesoru; modeli u otvorenom GGUF formatu u `LIBS:models/`; model je paket koji se dodaje ili uklanja kao program. Veličina prema memoriji: **mali** (oko 4 do 8 milijardi parametara) za 8 do 16 GB, **srednji** (oko 20 do 35 milijardi; mixture-of-experts modeli dobro rade na procesoru) za 32 GB i više, kao vlasnikov Threadripper sa 64 GB i Arc B580 sa 12 GB | llama.cpp (Georgi Gerganov, 2023); GGUF (2023); Ollama (2023) | 3 č-m | u planu za 1.2 |
| 669 | **Koji model: najbolji zaista otvoren, izabran probom**: pravilo je otvorena licenca (Apache 2.0 ili MIT), težine koje smemo da stavimo na ISO i, gde je dovoljno dobro, i otvoreni podaci za učenje. Kandidati danas: **OLMo** (Ai2, potpuno otvoren: težine, podaci i kod, Apache 2.0) i **Apertus** (Swiss AI, 2025, potpuno otvoren, više od hiljadu jezika; srpski potvrđujemo našom probom) kao podrazumevani zbog otvorenosti; **Qwen** (Apache 2.0) i **gpt-oss** (Apache 2.0) kao jači izbori sa otvorenim težinama. Modeli se menjaju na nekoliko meseci, pa se izbor pravi u 1.2 našom probom na **srpskom i engleskom** (pisanje, sažetak, Neo pomoć, odgovori iz pretrage), a rezultat se objavljuje | OLMo (Allen Institute for AI, 2024); Apertus (EPFL, ETH Cirih i CSCS, 2025); Open Source AI Definition (OSI, 2024) | 2 č-m | u planu za 1.2 |
| 670 | **Pomoć u radu, u četiri nivoa**: *Isključen* (podrazumevano), *Nagoveštaj*, *Objašnjenje*, *Radi sa mnom* (sme da radi tek kad potvrdiš svaki korak). Vidi samo prozor koji mu pokažeš (traka menija kaže šta vidi); radi kroz portove programa (ARexx-slični Lux portovi svakog programa), pa može da kaže Abakusu da sabere kolonu ili Ormaru da preimenuje fotografije, a svaka izmena ide u Domarov dnevnik i može da se vrati. Profili: dete dobija najviše *Nagoveštaj*, kontrolni u školi ga isključuje (korisnički profili iz 1.1) | ARexx (William Hawes, Amiga, 1987); AppleScript (Apple, Mac, 1993); Model Context Protocol, otvoreni standard za alate (2024) | 3 č-m | u planu za 1.2 |
| 671 | **Pretraga veba koja je tvoja**: kad dozvoliš, Pitaj Neo pretražuje kroz pretraživač samog pregledača (podrazumevano Mojeek, DuckDuckGo NoAI ili tvoj SearXNG server), čita stranice na tvom računaru i odgovara sa **linkovima ka izvorima**; računar napuštaju samo reči pretrage. Pregledač dobija *Sakrij AI okvire na stranicama*: čet-oblačići i AI odgovori koje sajtovi guraju se sakrivaju, pa je jedini asistent onaj koji si ti izabrao | SearXNG (2021); Perplexica (2024, otvoren „answer engine”); uBlock Origin liste filtera (2014) | 2 č-m | u planu za 1.2 |
| 672 | **Gde ga nalaziš**: Dijanino dugme u Neo meniju i padajući meni Pomoć › Pitaj Neo, desni klik na izabran tekst ili fajl (*Pitaj Neo o ovome*, *Sažmi*, *Prevedi*, pored prevodioca), taster (Win+Space), glas kroz SPEAK; Neo DOS `ASK "pitanje"`; Podešavanja › Asistent prikazuje model, njegovu licencu, veličinu i jedan veliki prekidač *Isključi* | Spotlight (Apple, 2005); Amiga `SPEAK:` (1985); KDE KRunner (2008) | 1 č-m | u planu za 1.2 |
| | **Koraci 668 do 672** | | **11 č-m** | |

Srpski ugao: srpski na prvom mestu, latinica i ćirilica, sa srpskim skupom za probu (školski tekstovi, javna uprava, sleng u duhu Vukajlije samo ako ga korisnik uključi); otvoreni resursi za srpski jezik (na primer CLASSLA alati i korpusi srpskog jezika Univerziteta u Beogradu) dobrodošli su za probu; odgovore nosi Dijana, pa asistent ima poznato lice, a ne brend.

### Verzija 1.2: rukopis, dodir, humor stanara i asembler (koraci 692 do 695)

Vlasnik je tražio (11. decembar 2026): *„Rukopis ubaci u 1.2 ako nije prekomplikovan. Ubaci i touchscreen, humor bazu za maskote, asambler.”* Samo dokumentacija, ništa nije kodirano. Ista pravila kao za 663 do 672: bez novog programa, svaka stavka dobija ikonu ili mesto u Neo meniju i stavku u padajućem meniju, prvo x86_64, ARM netestiran dok se ne javi ARM tester.

**Da li je rukopis prekomplikovan za 1.2?** Nije, ako dođe u dva dela. Slova i kratke reči napisane u polje za pisanje koje uči tvoj rukopis su poznat i mali posao (CellWriter je to radio na Linuxu 2007, bez oblaka): oko 2 č-m. Slobodni redovi pisanih slova i cele beleške traže mali otvoreni model za prepoznavanje, obučen za srpsku latinicu i ćirilicu, a otvorenih podataka srpskog rukopisa za obuku ima malo: još oko 3 č-m, i ta polovina **može da se pomeri u kasniju verziju** ako naša proba pokaže da nije dovoljno dobra. Zato korak 692 ostaje u 1.2, a njegova druga polovina nosi oznaku *može da se pomeri*.

| Korak | Šta | Inspirisano (izvor, platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 692 | **Rukopis**: deo 1, polje za pisanje (u tastaturi na ekranu iz koraka 693 i u Podešavanja › Dodir i olovka) gde prstom ili olovkom pišeš slova ili reč i to postaje tekst u bilo kom programu; uči tvoj rukopis iz nekoliko primera; srpska latinica i ćirilica od početka, sa srpskim rečnikom za pogađanje reči; pokreti za razmak, brisanje i novi red. Deo 2, *može da se pomeri u kasniju verziju*: pišeš slobodno u Quill-u ili Beleškama i red postaje tekst, kroz mali otvoreni model (klase TrOCR, MIT licenca) koji radi na samom računaru, nikad u oblaku; mastilo se čuva pored teksta. Neo DOS `HANDWRITING` pokazuje stanje i obučava | Apple Newton MessagePad (Apple, 1993); Graffiti (Palm, 1996); CellWriter (Linux, 2007); TrOCR (Microsoft Research, 2021, MIT licenca) | 5 č-m (2 + 3) | u planu za 1.2, deo 2 može da se pomeri |
| 693 | **Radni sto za ekrane osetljive na dodir**: na drajverima iz koraka 637 (1.1) radni sto postaje zgodan za prst: veće mete same od sebe dok dodiruješ, i nazad kad uzmeš miš; dugi pritisak je desni klik (korak 613); prevlačenje sa leve ivice otvara Neo meni, odozdo Traku, odozgo traku menija; prozori i ekrani se vuku prstom (uključujući Amigino povlačenje ekrana); štipanje za zum u Albumu, Mapi, NeoPhoto-u i Quill-u; tastatura na ekranu sa srpskom latinicom, ćirilicom i engleskim rasporedom i poljem za pisanje iz koraka 692. **Miš i tastatura uvek rade dalje**, kao rezerva i kao glavni način za one kojima tako više odgovara. Podešavanja › Dodir i olovka (padajući meni Podešavanja › Dodir i olovka); Neo DOS `TOUCH`, `TOUCH CALIBRATE` | HP-150 ekran na dodir (Hewlett-Packard, 1983); iPhone multitouch (Apple, 2007); Windows 8 dodir (Microsoft, 2012); GNOME tastatura na ekranu (Linux, 2000-e, treba proveriti) | 3 č-m | u planu za 1.2 |
| 694 | **Fajl humora za stanare**: jedan običan tekstualni fajl po jeziku (`S:humor/sr.txt` i `en.txt`, tvoja kopija u `ENVARC:humor/`), jedna rečenica po redu, sa oznakama po želji za stanara (`[dijana]`, `[mangulica]`, `[cat]`, `[chimp]`) i trenutak (`[bin]`, `[start]`, `[copy]`, `[error]`, `[night]`, `[silly]`). Kad je **Humor** uključen, izabrani stanar (korak 620) kaže rečenicu u svom oblačiću u zgodnim trenucima, najviše jednom u nekoliko minuta. Fajl menjaš u Quill-u ili bilo kom uređivaču teksta, ili sa `HUMOR ADD "..."`; `HUMOR` kaže jednu rečenicu, `HUMOR OFF` ih zaustavlja. Šašavi mod ([EASTER-EGGS.sr.md](EASTER-EGGS.sr.md)) uzima rečenice iz istog fajla. Važe pravila za skrivene šale: jedan prekidač gasi sve šale, nikad tokom školskog testa ili rada preko celog ekrana, dečji profil prikazuje samo rečenice označene sa `[kids]`. Neo meni › Humor i padajući meni Podešavanja › Zabava › Humor | `fortune` (Unix V7, 1979); Talking Moose (Mac, 1986); `SAY` (Amiga Workbench 1.x, 1985) | 1 č-m | u planu za 1.2 |
| 695 | **Asembler tamo gde merenje pokaže korist**: Rust ostaje glavni jezik. Neo već ima male delove u asembleru za pokretanje i prekide (`fortress/src/arch/x86_64/boot.S` i `isr.S`). U 1.2 **prvo merimo** (`PROFILE` sa brojačima procesora i brojačem takta) i pišemo ručnu putanju u asembleru samo tamo gde jasno pobeđuje Rust sa intrinzicima: ulaz i izlaz prekida i sistemskih poziva, prebacivanje zadataka, kopiranje i punjenje memorije (`rep movsb` na procesorima koji to rade brzo), ulazne tačke pri pokretanju. Svaki deo zadržava Rust blizanca, test koji poredi oba i merenje u dokumentaciji; ARM dobija svoju verziju kasnije (netestirano dok se ne javi ARM tester). Merač › Brzina pokazuje koje su putanje u upotrebi | AmigaOS Exec u 68000 asembleru (Commodore, 1985); MenuetOS (2000) i KolibriOS (2004), sistemi u asembleru; Linux `entry_64.S` (2008) | 1,5 č-m | u planu za 1.2, posle merenja |
| | **Koraci 692 do 695** | | **10,5 č-m** | |

Srpski ugao: polje za pisanje zna *đ, ž, č, ć, š* i svako ćirilično slovo, i uči školski rukopis iz srpskih bukvara; fajl humora počinje našim rečenicama na srpskom (Čika Bre iz ćirilične teme, sopstvene rečenice u duhu narodnih priča o Eri), nikad prepisanim sa sajtova; rasporedi na dodir za srpsku latinicu i ćirilicu.

## Inspiracije → koraci

Svaka inspiracija koja je u planu, sa koracima koji je koriste. Godine i autori označeni sa „treba proveriti” na tematskim stranama ostaju takvi i ovde.

| Izvor | Platforma | Godina | Koraci | Grupa |
| --- | --- | --- | --- | --- |
| AmigaOS Exec, zadaci i poruke | Amiga | 1985 | niti na svakom procesoru, 206, 268 do 269 | 1, 2, 5 |
| Reset Ctrl+Amiga+Amiga | Amiga | 1985 | 138 | 1 |
| Guru Meditation | Amiga | 1985 | 144 | 1 |
| `T:` u `RAM:` | Amiga | 1985 | 141 | 1 |
| `ENV:` i `ENVARC:` | AmigaOS 2.0 | 1990 | 134 do 136 (gotovo), 148, 277 do 278 | 1, 3 |
| `$VER:` i `VERSION` | AmigaOS | 1985, 1990 | 137 (gotovo) | gotovo |
| AmigaDOS handleri `NIL:`, `PIPE:`, `SPEAK:` | Amiga | 1985 | 274 do 276 | 5 |
| AmigaDOS `ASSIGN`, `#?`, šabloni | Amiga | 1985 | 245 do 250 | 5 |
| Povlačenje ekrana, klizanje u Traku | Amiga | 1985 | 128 do 129 (gotovo) | gotovo |
| Early Startup Control | Amiga Kickstart 2.0 | 1990 | **148** | 1 |
| AmigaGuide | Amiga | 1992 | 142, 366 do 369 | 1, 2 |
| Locale | AmigaOS 2.1 | 1992 | 372 do 374 | 2 |
| AHI | Amiga | 1996 | 146, 331 do 332 | 1, 5 |
| CyberGraphX, Picasso96 (RTG) | Amiga | 1995, 1996 | 333 do 336 | 1 |
| FFS, SFS, PFS3 | Amiga | 1988, 1998, 1990-te | 339 do 344 | 1 |
| MUI, MagicWB | Amiga | 1993 | 222 do 228 | 2 |
| MUI okviri i dugmad za svaki prozor (Stefan Stuntz); Aqua; KDE Plasma 5 Breeze; uglovi u Windows 11; libadwaita | Amiga, Mac OS X, Linux, Windows | 1993, 2001, 2014, 2021, 2022 | **696** | 2 |
| Workbench 3.1, AROS | Amiga, otvoreni kod | 1994, 1995 | 305 | 4 |
| AmigaOS 4.1, Reaction | Amiga | 2008 | 304 | 4 |
| ARexx | Amiga | 1987 | 233 do 244 | 5 |
| YAM, WookieChat | Amiga | 1995, 2000-te | 198 do 202 | 5 |
| MovieShop, VLab Motion | Amiga | 1995 | 286 do 291 | 5 |
| CDTV, CD32 | Amiga | 1991, 1993 | 292 do 297, 310 do 315 | 4, 5 |
| AmigaOS skup funkcija (Zune, Wanderer, DOpus 5, FS-UAE) | Amiga | 1985 do 1994 | još bez broja | 5 |
| Ambient, Grunch, Iris, montiranje ISO-a, Isečci | MorphOS | 2000-te, oko 2012 | 215 do 221, 279 do 280, 304 | 3, 4, 5 |
| p.OS, Amithlon, Amiga Anywhere | Amiga | 1990-te, 2002, 2000-te | 351 do 354 | 5 |
| SuperBASIC, QDOS tasteri | Sinclair QL | 1984 | 258 do 266 | 5 |
| QL dugme za reset | Sinclair QL | 1984 | **149** | 1 |
| ICE | Sinclair QL | 1985 | **149**, 267, 285 | 1, 4 |
| Pointer Environment | Sinclair QL | 1986 | **149**, 267 | 1, 4 |
| Meni sesije na ekranu za prijavu | Linux (GDM, LightDM) | 2000-te | **148**, **438** | 1 |
| Vraćanje sesije, Resume | GNOME, KDE, Mac OS X | 2000-te, 2011 | **438** | 1 |
| AmigaDOS `AVAIL` (CHIP i FAST) | Amiga | 1985 | **442** | 1 |
| MUI animirane slike, merač u Workbench-u | Amiga | 1985, 1990-te | **443** | 2 |
| IconEdit, Kaleidoscope, Appearance Manager | Amiga, Mac OS | 1985, 1990-te, 1997 | **439**, **440** | 4 |
| Winamp skinovi i AVS, MilkDrop, projectM | Windows, Linux | 1997 do 2003 | **441** | 4 |
| Toolkit II | Sinclair QL | 1986 | 258 do 266 | 5 |
| ZX Spectrum 128, Spectrum Next, NextBASIC | Sinclair, Spectrum Next | 1986, 2017 | 258 do 266, 308 | 4, 5 |
| BASIC 65 | MEGA65 | 2020 | 258 do 266 | 5 |
| SymbOS | Amstrad CPC | 2006 | 267, 269 | 4, 5 |
| GEOS | Commodore 64 | 1986 | 307 | 4 |
| OS-9 | Microware | 1979 | 270 do 273 | 5 |
| Atari TOS i GEM, FreeMiNT, N.AES, Calamus | Atari ST | 1985, 1998, 1987 | 322 do 324, 345 do 350 | 4, 5 |
| Lisa Office System, System 7, Platinum | Apple | 1983, 1991, 1997 | 139, Neo Srebro, Prvi sto | 1, 4 |
| Time Machine | Apple | 2007 | 361 do 365 | 3 |
| Pro Keyboard multimedijalni tasteri | Apple | 2000 | 329 do 330 | 5 |
| BeOS Replicants, Deskbar | BeOS | 1998, 1996 | 147, 206 do 209, 325 do 327 | 1, 2, 5 |
| Haiku Stack & Tile | Haiku | 2010 | 233 do 244 | 5 |
| RISC OS iconbar, greške, prevlačenje | Acorn | 1987 | 144, 190 do 193, 206 do 209 | 1, 2, 5 |
| NeXTSTEP Shelf | NeXT | 1989 | 190 do 193 | 5 |
| Plan 9 | Bell Labs | 1992 | 160 do 167, 298 do 303 | 1, 5 |
| io_uring | Linux | 2019 | 298 do 303 | 1 |
| ALSA, PipeWire | Linux | 1998, 2017 | 146, 331 | 1 |
| GNOME 2, MATE, Zorin OS, Ubuntu Dock, Deepin | Linux | 2002 do 2017 | 145, 319 do 321 | 1, 4 |
| Windows NT 4.0, 2000, 3.1, 95, ME, Vista, 7 | Microsoft | 1992 do 2009 | 145, 316 do 318 | 1, 4 |
| Neo Geo MVS i AES | SNK | 1990 | 292 do 297, 306 | 4, 5 |
| 3DO | The 3DO Company | 1993 | 292 do 297, 310 do 315 | 4, 5 |
| EmulationStation, Attract-Mode | Linux | 2012, 2013 | 292 do 297 | 5 |
| Winamp, AmigaAMP | Windows, Amiga | 1997 | 327 do 328 | 4, 5 |
| Android vidžeti, Live Caption | Google | 2009, 2019 | 325, 360 | 5 |
| Friend OS, FlowOS | veb | 2014, 2020-te | 355 | 5 |
| HexOS | Eshtek | 2024 | 356 | 5 |
| AnyVM | | 2020-te | 357 | 5 |
| MINIX 3, Redox, Theseus | | 2005, 2015, 2020 | 358 | 5 |
| NixOS | | 2003 | 358 | 5 |
| Qubes OS | | 2012 | 359 | 5 |
| Fuchsia | Google | 2016 | 359 | 5 |
| Dreamweaver, MetalWeb, RocketCake | | 1997, 2000-te | 194 do 197 | 2 |
| LocalSend, Veyon | | 2022, 2010-te | 201 do 205 | 5 |
| Organic Maps, OpenStreetMap | | 2021, 2004 | 210 do 214 | 5 |
| Cinelerra, DaVinci Resolve | Linux, Blackmagic | 2002, 2010-te | 286 do 291 | 5 |
| WCAG 2.0, AT-SPI2 i Orca | W3C, GNOME | 2008 | 150 do 159 | 2 |
| Flatpak | Linux | 2015 | 168 do 173 | 2 |
| fwupd | Linux | 2015 | 229 do 232 | 2 |
| Thunderbolt, USB4 | Intel i Apple, USB-IF | 2011, 2019 | 635 | 6 (1.1) |
| power-profiles-daemon, amd-pstate | GNOME, Linux | 2020, 2021 | 636 | 6 (1.1) |
| libinput, libcamera | Linux | 2014, 2018 | 637, 639 | 6 (1.1) |
| Sound Open Firmware | Intel, Linux Foundation | 2018 | 638 | 6 (1.1) |
| SDL GameControllerDB | SDL | 2013 | 640 | 6 (1.1) |
| TPM 2.0, FIDO2 | TCG, FIDO Alliance | 2014, 2018 | 641 | 6 (1.1) |
| OpenVINO | Intel | 2018 | 642 | 6 (1.1) |
| Arm SystemReady, Armbian | Arm, Linux | 2020, 2013 | 643, 644 | 6 (1.1) |
| EDAC, OpenRGB | Linux | 2006, 2019 | 645 | 6 (1.1) |
| sane-airscan, SANE | Linux | 2020, 1996 | 647 | 6 (1.1) |
| Poseidon USB | Amiga | 2002 | 648 | 6 (1.1) |
| NVK, Mesa | Linux | 2024, 1993 | 649 | 6 (1.1) |
| FireWire, ALSA FireWire | Apple, Linux | 1995, 2014 | 652 | 6 (1.1) |
| Greaseweazle, KryoFlux | PC | 2019, 2009 | 653 | 6 (1.1) |
| AmigaDOS `SER:` i `PAR:` | Amiga | 1985 | 654 | 6 (1.1) |
| BeOS niti, EEVDF, Thread Director | Be, Linux, Intel | 1995, 2023, 2021 | 658 | 6 (1.1) |
| LLVM BOLT, SLEEF, function multiversioning | LLVM, Clear Linux | 2018, 2016, 2015 | 659 | 6 (1.1) |
| Energy Aware Scheduling | Arm, Linux | 2019 | 660 | 6 (1.1) |
| Amiga Blitter, Mesa ACO, Vulkan Video | Commodore, Valve, Khronos | 1985, 2019, 2022 | 661 | 6 (1.1) |
| SysSpeed, AIBB, Phoronix Test Suite | Amiga, Linux | 1990-e, 2008 | 662 | 6 (1.1) |
| OpenXR, Monado, OpenHMD | Khronos, Collabora | 2019, 2019, 2013 | 663 | 6 (1.2) |
| xrdesktop, Stardust XR, SimulaVR | Linux | 2019, 2021, 2017 | 664 | 6 (1.2) |
| Virtuality arkadne mašine | Amiga 3000, W Industries | 1991 | 665 | 6 (1.2) |
| Proton, OpenComposite | Valve, Linux | 2018, 2019 | 666 | 6 (1.2) |
| llama.cpp, GGUF | otvoren kod | 2023 | 668 | 6 (1.2) |
| OLMo, Apertus | Ai2, Swiss AI | 2024, 2025 | 669 | 6 (1.2) |
| ARexx, AppleScript | Amiga, Mac | 1987, 1993 | 670 | 6 (1.2) |
| SearXNG, Perplexica | otvoren kod | 2021, 2024 | 671 | 6 (1.2) |
| Spotlight, KRunner | Mac, KDE | 2005, 2008 | 672 | 6 (1.2) |
| Ubuntu Apport, Feedback Hub, Grim Reaper izveštaj | Linux, Windows, AmigaOS 4 | 2007, 2015, 2006 | 691 | 1 |
| Apple Newton, Graffiti, CellWriter, TrOCR | Newton, Palm, Linux | 1993, 1996, 2007, 2021 | 692 | 6 (1.2) |
| HP-150, iPhone multitouch, Windows 8 dodir | HP, Apple, Microsoft | 1983, 2007, 2012 | 693 | 6 (1.2) |
| `fortune`, Talking Moose, `SAY` | Unix, Mac, Amiga | 1979, 1986, 1985 | 694 | 6 (1.2) |
| AmigaOS Exec u asembleru, MenuetOS, KolibriOS | Amiga, x86 | 1985, 2000, 2004 | 695 | 6 (1.2) |

## Novo: ICE Look ide rano, sa izborom izgleda i svojim Restartom (koraci 148 i 149)

Vlasnik je pitao (29. novembra 2026): *„Gde je moja QL tema i restart u njemu?”* a zatim tražio: *„Prebaci ICE Look znatno bliže onome što mogu da stignem u skorašnjim koracima, pre theme editora i centralnog, kao potpuno opcioni GUI selektor privremeni. Linux beše posle relogovanja može da promeni GUI.”*

**Gde je QL tema.** To je **ICE Look** ([THEMES.sr.md](THEMES.sr.md), delovi Q1 do Q11). Bila je planirana za korak 267, posle Neo Kit-a i fajla teme. Do danas **nije imala svoj restart**: Restart iz koraka 138 radi u svakom izgledu, ali ga ništa nije crtalo na QL način.

**Šta se menja, jednostavno rečeno.**

1. **Korak 148, izbor izgleda.** Kad se NBPOS pali, pre stola, mali prozor može da ponudi dva izgleda: *Neo Srebro* (uobičajeni) i *ICE Look*. Biraš strelicama ili mišem; ako ništa ne uradiš, posle 3 sekunde kreće poslednji izbor. Izbor se upisuje u `ENVARC:look`, pa se pamti. Može i iz Neo DOS-a: `SETENV look ice SAVE`. Kao na Linux ekranu za prijavu, gde biraš radno okruženje za sledeću sesiju, **novi izgled važi posle restarta** (korak 138) ili *Ponovo pokreni sto*; dok radiš, ništa se ne menja. Potpuno je izborno (isključuje se sa `SETENV lookchooser off SAVE`) i privremeno: kasnije njegovo mesto zauzimaju uređivač tema i centralni menadžer tema (koraci 224 i 309).
2. **Korak 149, rano izdanje ICE Look-a.** Boje stola, danas fiksne u programu, postaju mali zapis palete sa dva unosa, Neo Srebro i ICE Look. ICE Look donosi boje papira, mastila, trake i okvira, palete ICE 4 i ICE 8, četvrtaste prozore sa okvirom u boji i gedžete Pomeri, Veličina, Uspavaj i Esc nacrtane u QL stilu. Ostatak ICE Look-a (šare, ICE sto, font Neo QL, zvuci) ostaje u koraku 267.
3. **Restart u ICE Look-u (deo Q12).** Stavka **RESET** u ICE traci stola, mali kvadrat u boji trake, po dugmetu za reset sa strane Sinclair QL-a (1984). Klik postavlja isto pitanje kao Restart u Neo meniju (korak 138), nacrtano kao QL prozor sa informacijom: *Restart*, *Ugasi*, *Otkaži*. Tasteri su isti u svakom izgledu: **Ctrl+Win+Neo** (Ctrl+Amiga+Amiga), **Ctrl+Alt+Del** i **Ctrl+Win+Esc**. Kao izborni omaž, posle restarta u ICE Look-u početni ekran može da pita *F1 Sto · F2 Neo DOS*, po QL-ovom pitanju F1 i F2 pri paljenju (1984); podrazumevano isključeno, najviše 3 sekunde.

Bez novog programa: izbor je deo starta, izgled je deo stola. Oko 1,5 č-m za oba koraka. Mala slika za preview dolazi sa korakom 149; HTML demo i video tek na prekretnici.

Inspirisano: meni sesije u Linux menadžerima prijave (GDM i LightDM, 2000-te); Amiga Early Startup Control (Kickstart 2.0, 1990); Sinclair QL dugme za reset i pitanje F1/F2 pri paljenju (Sinclair Research, 1984); QL ICE (Eidersoft, 1985); prozori sa informacijom u QJump Pointer Environment-u (1986).
