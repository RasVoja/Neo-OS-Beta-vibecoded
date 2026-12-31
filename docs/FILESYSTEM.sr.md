# Fajl sistemi: Neo disk, i svaki drugi disk

[English](FILESYSTEM.md) · **Srpski** · Plan, 29. novembar 2026.

**Gde smo danas:** Tvrđava ima blok uređaje (virtio, i NVMe na računarima, samo za čitanje osim ako je to Neo disk) i prvi fajl sistem u koji može da se piše: fajlovi se dodaju u ustar arhivu, pa je `tar` i dalje čita ([STATUS.sr.md](STATUS.sr.md)). Nativnog Neo fajl sistema još nema, ni stranih fajl sistema, ni instalera ([INSTALLER.sr.md](INSTALLER.sr.md)). Ova strana ih planira. Sve ovde je **[1.0]**: samo softver, na običnim x86_64 i ARM računarima.

## Nativni Neo fajl sistem

| # | Osobina | Kako |
|---|---|---|
| F1 | **Bez swapa** | NBPOS nikad ne upisuje memoriju u swap particiju ili fajl: nema usporavanja od straničenja, manje se troši SSD i nema tajnih kopija tvoje memorije na disku. Kad memorije ponestane, mala oblast **sažete memorije** (u RAM-u, kao zram) primi višak, Domar rano upozori i kaže koji zadatak troši najviše, a program se zamoli da sačuva pre nego što se išta zatvori. |
| F2 | **Malo ili nimalo fragmentacije** | **Copy-on-write** raspored sa **ekstentima**: fajl se upisuje u dugim nizovima u slobodan prostor, nikad se ne krpi u sredini; mali fajlovi se pakuju zajedno, a tihi prolaz u pozadini ponovo spaja fajl koji se razdelio, samo kad računar miruje i radi na struju. |
| F3 | **Žurnal i kontrolni zbirovi sami od sebe** | Svaka promena se prvo upiše u kratak **dnevnik namera**, pa nestanak struje ostavi disk ili pre ili posle promene, nikad između; svaki blok ima kontrolni zbir, oštećen fajl se imenuje, ne služi se tiho. Ništa ne treba uključivati. |
| F4 | **Brzo nalaženje fajlova** | Imena i atributi (oznake, ocena, autor, datum snimanja) stoje u **indeksu B+ stabla** pored podataka, pa pretraga i prikazi Ormara odgovaraju odmah, bez posebne baze za indeksiranje. |
| F5 | **Dinamički keš diska** | Pri montiranju NBPOS pročita kakav je disk (NVMe, SATA SSD, hard disk, USB štapić, SD kartica), da li ima sopstveni **keš za upis** i koliki (iz NVMe i ATA identify podataka) i nekoliko sekundi meri njegovu brzinu. Brz NVMe dobija mali RAM keš i direktne upise; sporiji disk dobija više RAM-a za **keširanje i baferovanje**, duže unapred čitanje i grupisane upise, po meri slobodne sistemske memorije, i odmah se smanjuje kad programima zatreba. |
| F6 | **Sistemski deo je zaštićen** | Sam NBPOS živi na **sistemskom volumenu samo za čitanje, potpisanom**, u dve kopije (A i B, kao u Obnovi), montiranom samo za čitanje i proverenom pri pokretanju, dok sistem ne pređe u ROM na konceptnom hardveru. Programi i korisnik ne mogu slučajno da ga promene; ažuriranje upiše drugu kopiju i prebaci se. |
| F7 | **Tvoj deo je na prvom mestu** | Tvoja podešavanja (`ENV:` i `ENVARC:`, po deset verzija, [ADVANCED.sr.md](ADVANCED.sr.md)), tvoji dokumenti i podaci tvojih programa žive na **posebnom korisničkom volumenu**. On je **iznad** svake sistemske komponente: ažuriranje ili reset sistema ga nikad ne prepisuje, pre svakog ažuriranja pravi se **snimak stanja**, a oštećen sistem može ponovo da se instalira dok korisnički volumen ostaje kakav jeste. |

**Inspirisano (platforma, godina):** BeOS BFS (Be Inc., Dominic Giampaolo, 1997) za žurnal, atribute i indeks; ZFS (Sun Microsystems, 2005) za copy-on-write, kontrolne zbirove i snimke stanja; Plan 9 iz Bell Labs (1992) za pogled na prostor imena po programu; A/B sistem samo za čitanje u ChromeOS-u (Google, 2011) i Androidu (Google, 2017) za zaštićeni sistemski deo.

## Svaki drugi disk: čitanje i pisanje

NBPOS čita i piše diskove koje već imaš. Svaki fajl sistem je **hendler**: mali odvojeni program koji disku da ime (`USB0:`, `WIN:`, `WORK:`) u Neo DOS-u i ikonu u Ormaru.

| Fajl sistem | Gde ga srećeš | Čitanje | Pisanje | Kroz |
|---|---|---|---|---|
| **FAT32** | USB štapići, SD kartice, EFI particije | da | da | hendler u Tvrđavi (radi od 11. decembra 2026, korak 527) |
| **exFAT** | veliki USB štapići i SD kartice, kamere | da | da | hendler u Tvrđavi (otvorena specifikacija od 2019; radi od 11. decembra 2026, korak 527) |
| **ext3 / ext4** | Linux diskovi, kartice Raspberry Pi-ja | da | da | Linux domen drajvera |
| **NTFS** | Windows diskovi | da | da | Linux domen drajvera (kernelov `ntfs3`, `ntfs-3g` kao rezerva); nikad Windows sistemska particija dok je Windows u hibernaciji. Danas (korak 344, 11. decembar 2026) mali hendler u Tvrđavi već **čita** NTFS: Windows particija je `DH1:`, samo za čitanje |
| **btrfs** | Linux diskovi (Fedora, openSUSE) | da | ne (kasnije) | Linux domen drajvera |
| **ISO 9660 / UDF** | CD, DVD, ISO fajlovi | da | ne | hendler u Tvrđavi |
| **OFS / FFS** (Amigin Old i Fast File System) | Amiga hard fajlovi, CF kartice, ADF slike disketa | da | da | prvo Linux drajver `affs`, zatim Neo hendler |
| **SFS** (Smart File System) | AmigaOS 4, MorphOS i AROS diskovi | da | da | Neo hendler iz otvorenih SFS izvora (licenca se proverava, ostaje odvojen program) |
| **PFS3** (Professional File System) | klasični Amiga hard diskovi | da | ne (kasnije) | Neo hendler iz otvorenih pfs3aio izvora (licenca se proverava) |

Amiga diskovi se u Ormaru vide sa svojim Amiga imenima volumena (`Workbench:`, `Work:`), sa Amiga `.info` ikonama gde ih fajl ima, i mogu odmah da se predaju FS-UAE-u u Arkadi.

**Inspirisano (platforma, godina):** AmigaOS FileSystem hendleri i liste za montiranje (Commodore, 1985; FFS 1988), sa `L:FastFileSystem` i `DEVS:DOSDrivers`; Haiku dodaci za fajl sisteme (od 2002); FUSE (2005).

## Dodavanje fajl sistema: modul, nikad ponovno prevođenje kernela

Novi fajl sistem je **jedan potpisan modul** sa kratkim fajlom opisa (koje tipove particija služi, samo čitanje ili čitanje i pisanje, na čemu se zasniva, licenca). Spusti ga u `L:` ili instaliraj iz Riznice, i `MOUNT` u Neo DOS-u ili dvoklik u Ormaru ga odmah koristi, bez restarta i bez ponovnog prevođenja kernela. Hendler radi kao sopstveni zadatak sa pristupom samo svom disku, pa neispravan hendler ne može da ošteti sistem ili drugi disk. Volonteri na isti način mogu da napišu hendlere za druge sisteme (HFS+, BeOS BFS, RISC OS FileCore, slike QL i Spectrum disketa).

## Instalacija: bez biranja fajl sistema, bez smaranja

Instaler traži **jednu slobodnu particiju**, ili uradi **pametnu promenu veličine** poslednje particije i stavi NBPOS **na kraj diska** kad je drugi sistem već tu (dual boot). Korisnik nikad ne bira fajl sistem: NBPOS uvek sam pravi svoje sistemske i korisničke volumene unutar svoje particije. Neo particija ima sopstveni GPT tip, pa joj **Windows ne daje slovo, a Linux je ne montira**; alati za diskove i dalje pokazuju da particija postoji (nije sakrivena od njih, samo se ne otvara), što je čini poštenom i bezbednom. Detalji i rečenice plana: [INSTALLER.sr.md](INSTALLER.sr.md).

## Demo i video

Planirano: `docs/html/sr/demo/neo-diskovi.html` (EN: `neo-disks.html`) sa Ormarom koji jedan pored drugog pokazuje Neo disk, Windows disk, Amiga hard fajl i USB štapić, i karticu keša za svaki; video od 0:40 snimljen iz njega, označen „plan, još nije kodirano“. Renderuje se na sledećoj prekretnici, ne sada.

## Koraci kodiranja i procena

Posle koraka 338 ([INSTALLER.sr.md](INSTALLER.sr.md), Neo for Retro PC):

| Korak | Posao |
| --- | --- |
| 339 | Nativni Neo fajl sistem, deo 1: copy-on-write sa ekstentima, dnevnik namera, kontrolni zbirovi blokova; QEMU test nestanka struje |
| 340 | Deo 2: indeks B+ stabla za imena i atribute, pakovanje malih fajlova, prolaz defragmentacije u mirovanju; bez swapa, sažeta memorija i rano upozorenje Domara |
| 341 | Dinamički keš diska: vrsta diska, njegov keš za upis i brzina pročitani pri montiranju; RAM keš, unapred čitanje i grupisanje upisa po meri slobodne memorije |
| 342 | Zaštićen sistemski volumen (samo za čitanje, potpisan, A i B) i korisnički volumen iznad njega: snimci stanja pre svakog ažuriranja, ponovna instalacija bez diranja korisničkog volumena |
| 343 | Strani hendleri: FAT32, exFAT, ISO 9660 i UDF u Tvrđavi; ext3/4, NTFS i btrfs (čitanje) kroz Linux domen drajvera; Amiga OFS/FFS, SFS, PFS3 (čitanje) |
| 344 | Hendleri kao moduli: modul i fajl opisa, `L:` i Riznica, `MOUNT`, jedan zadatak po hendleru; sopstveni GPT tip instalera, jedna slobodna particija ili pametna promena veličine na kraju diska |

Oko **34 čovek-meseca**: nativni fajl sistem 16 (koraci 339 i 340), keš 3, zaštićeni sistemski i korisnički volumeni 4, strani i Amiga hendleri 8, hendleri kao moduli i pravilo instalera 3.

Vidi i [FEATURES.sr.md](FEATURES.sr.md), [INSTALLER.sr.md](INSTALLER.sr.md), [ADVANCED.sr.md](ADVANCED.sr.md), [AMIGA.sr.md](AMIGA.sr.md), [GRAPHICS.sr.md](GRAPHICS.sr.md).

## Stanje, 10. decembar 2026

| Korak | Kodirano |
| --- | --- |
| 339 | na dnevniku diska (već copy-on-write): CRC-32 u zaglavlju svakog novog fajla, proverava se pri čitanju; `FSCHECK` proverava ceo disk |
| 340 | indeks imena: B-stablo po imenu, čita se jednom, pravi se ponovo posle pisanja |

## Diskovi na radnom stolu i imena particija (S-184, 31. decembar 2026)

Vlasnikov test S-184: "nemam USB ikonu", "kada ću videti Windows diskove kao ikone?", "trebaće mi i DATA hard disk", "kada disk ima naziv, kao DATA, lepo bi bilo da se prikaže ime particije; sistemski nazivi ostaju, ali na Amigi su radila i imena uređaja".

| Šta | Sada |
| --- | --- |
| Ikone na stolu | Ispod DH0:, RAM: i Kante dolaze montirani volumeni: `USB0:` i `USB1:` (stikovi, montiraju se sami kad se utaknu), `DH1:` (Windows) i `DH2:` (DATA disk). Ikona dođe kad je volumen tu i ode kad se stik izvuče (provera na dve sekunde); dupli klik otvara fioku |
| Ime ispod ikone | Sopstveno ime particije (`DATA`, `Windows`, ime stika); bez njega, sistemsko ime (`USB0:`) |
| `DH2:` | Sledeći disk sa fajlovima, samo za čitanje: drugi NVMe disk (`DISK2` u `MOUNT`), NVMe namespace ili SATA disk koji nije DH1:-ov; ako ga nema, druga particija prvog diska pored Windows-a. `MOUNT DH2: DISK2 1` uzima drugi, `DISMOUNT DH2:` ga pušta |
| Imena kao volumeni | `DIR DATA:`, `CD DATA:`, `COPY DATA:fajl RAM:` rade kao `DH2:` kad se DH2: particija zove DATA, kao imena volumena u AmigaDOS-u (1985). Sistemska imena imaju prednost |
| Čitljivi natpisi | Imena ispod ikona imaju obris od jednog piksela u boji koja se ističe od slova, pa se čitaju na svakoj pozadini i pre nego što se izaberu |
| Ikone i izgled | Ikone prate izgled (33 seta, po jedan za svaki izgled), osim ako je set izabran ručno: `ICONS SET LOOK` ih ponovo vezuje za izgled |
