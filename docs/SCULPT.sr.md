# Sculpt OS: pametni principi za Neo

[English](SCULPT.md) · **Srpski** · Analiza, 16. decembar 2026. Samo dokumentacija, ništa nije kodirano.

**Pitanje vlasnika (12. decembar 2026):** *„Koje pametne principe možemo da primenimo od SculptOS-a?”*

**Sculpt OS** je radni sistem firme Genode Labs (Drezden), napravljen od Genode OS Framework-a, istog okvira na koji Neo Tvrđava prelazi (odluka 0001, potvrđena 11. decembra 2026: prelazak na Genode posle prvog uspešnog starta na WRX80). Poslednje izdanje je **Sculpt OS 26.10** (30. oktobar 2026): prvo izdanje sa sopstvenim Genode mikrokernelom, USB drajver koji se uklanja i ponovo pokreće bez prekida za USB uređaje, Goa SDK koji radi na samom Sculpt-u, skalabilan pokazivač miša i britanska tastatura. **Sculpt OS 26.04** (30. april 2026) je otvorio ceo sistem korisniku: plan sistema je živ, promena se primenjuje odmah, a veze između delova menjaju se dok sistem radi, u čitljivom HID formatu.

**Kratak odgovor:** Neo već ima dobar deo Sculpt duha (Čuvar sistema koji ponovo pokreće pale drajvere, Boje poverenja, kartica dozvola, `SYS:` samo za čitanje sa A/B povratkom, potpisana Obnova). Šest principa još nemamo, i svi staju u postojeće programe (Domar, Brava, Podešavanja, Riznica, Neo DOS), bez novih aplikacija. Pošto Tvrđava prelazi na Genode, većinu toga dobijamo skoro na poklon iz samog okvira: treba nam Neo lice za to.

## Šta Neo već ima, a šta uzima

| # | Sculpt princip | Šta Neo već ima | Šta Neo dodaje | Korak |
| --- | --- | --- | --- | --- |
| S1 | Graf komponenti u Leitzentrale: vidiš svaki deo sistema i ko koga koristi | Domar (zadaci, procesor, memorija) | **Mapa sistema** u Domaru, sa *Pogled unutra* | 779 |
| S2 | Rutiranje sposobnosti: program vidi samo ono što mu je izričito dodeljeno | kartica dozvola (359), Brava | **Daj samo ovo**: fascikla, mreža, kamera po izboru; ostava i snimak ekrana samo na tvoj potez | 780 |
| S3 | Kvote memorije i procesora po komponenti | Domar meri | **Budžet po programu**: program koji preraste svoj budžet staje sam, sto nikad ne zamrzne | 781 |
| S4 | Leitzentrale uvek dostupna, crta je sistem, ne radna površina | Ctrl+Shift+Esc otvara Domar | **Kontrolna tabla** preko celog ekrana, radi i kad se sto zaglavi | 782 |
| S5 | Osnova bez stanja: sve tvoje promene su na jednom mestu (`/config`), sistem uvek može da krene čist | `SYS:` samo za čitanje, `ENVARC:` sa 10 verzija, Prva pomoć | **Čist start** i **Šta sam promenio** | 783 |
| S6 | Depo: više izdavača, svaki potpisan svojim ključem, više verzija jednog programa jedna pored druge | Riznica, potpisana Obnova sa A/B povratkom za ceo sistem | **Izdavači i verzije po programu** u Riznici | 784 |
| S7 | Goa SDK na samom Sculpt-u: programi se prave, grade i testiraju na istom sistemu | Application SDK planiran za 1.1 | **Neo pravi Neo** (1.1) | 785 |
| S8 | Drajver koji se zamenjuje dok radi (USB u 26.10) | Čuvar sistema i zamena bez restarta (358) | ništa novo; posle prelaska na Genode 358 koristi Genode mehanizam umesto sopstvenog | 358 |
| S9 | Čitljiv živi format konfiguracije (HID umesto XML-a) | `ENV:` fajlovi sa verzijama | deo koraka 779 (*Pogled unutra*) | 779 |

## Novi koraci

Ista pravila kao za sve korake: nijedan novi program; svaka funkcija ima ikonu ili mesto u start meniju i stavku u padajućem meniju; prvo x86_64, ARM netestiran dok se ne javi ARM tester; SR i EN zajedno.

### 779 Mapa sistema u Domaru (1.0, oko 2 č-m)

Domar dobija karticu **Mapa sistema**: živi crtež svih delova sistema (drajveri, servisi, programi) kao kutija i linija između njih. Linija kaže ko koga koristi: koji program piše na koji disk, ko ima mrežu, ko sluša mikrofon, ko gleda kroz kameru, ko crta na grafičkoj. Klik na kutiju: memorija, procesor, otvoreni fajlovi, *Ponovo pokreni*, *Zaustavi*. **Pogled unutra:** svaka kutija pokazuje svoja podešavanja i trenutno stanje u čitljivom tekstu; izmena se primenjuje odmah, a stara verzija ostaje u `ENVARC:`.

- Gde: start meni › Sistem › **Mapa sistema** (ikona: kutije spojene linijama); Domar meni **Prikaz › Mapa sistema** (Ctrl+M); Neo DOS `SYSMAP` (tekstualni spisak veza).
- Srpski ugao: izgled **Dispečerska tabla**, po uzoru na stare JŽ dispečerske table sa lampicama i šinama: drajveri su stanice, veze su pruge, zauzeta pruga svetli. Natpisi na latinici i ćirilici.
- Inspirisano: Sculpt OS graf komponenti i *inspect* pogled u Leitzentrale (Genode Labs, 2018 i dalje), živi plan sistema u HID formatu (Sculpt OS 26.04, 2026), Haiku Process Controller (2000-te).

### 780 Daj samo ovo (1.0, oko 2 č-m)

Kartica dozvola iz koraka 359 postaje **ruta**: umesto *Dozvoli pristup fajlovima* pita *Koju fasciklu?* i program vidi samo nju (ne ceo `DOCS:`); mreža da ili ne, ili samo lokalna mreža; koja kamera i koji mikrofon. Kasnije se menja prevlačenjem linije u Mapi sistema ili u Bravi. Dva tiha pravila po Sculpt-u: **ostavu čita samo program u fokusu, i to tek kad ti nalepiš**, a **snimak ekrana i deljenje ekrana** traže tvoj izbor svaki put (ili *Uvek za ovaj program* u Bravi).

- Gde: Brava u start meniju (postojeća ikona katanca); u svakom programu **Program › Šta ovaj program vidi…**; desni klik na program u Traci › *Šta vidi*; Neo DOS `ROUTE`.
- Srpski ugao: rečenice kartice na oba pisma, obične reči („Ovaj program vidi samo fasciklu *Škola 2026*”); u Dečjoj sobi rute bira roditelj.
- Inspirisano: Genode rutiranje sposobnosti (Genode Labs, 2008 i dalje), Sculpt dijalog za pokretanje sa izborom veza (2018), pravila ostave po fokusu u Sculpt-u; Fuchsia (2016) i Android dozvole po fascikli (2019) viđeno i u.

### 781 Budžet po programu (1.0, oko 1,5 č-m)

Svaki program ima budžet memorije i udeo procesora, vidljiv u Domaru kao traka. Kad program preraste budžet, Neo ga pita (*Daj još 512 MB* ili *Zaustavi*), a ne gasi nasumično drugi program. Sto, Traka, Neo DOS i Kontrolna tabla imaju rezervisanu memoriju, pa **miš i Traka nikad ne zamrznu** zbog jednog gladnog programa. Podrazumevani budžeti su velikodušni; običan korisnik ih ne vidi dok ne zatrebaju.

- Gde: Domar **Program › Budžet…**; Podešavanja › Napredna podešavanja › Budžeti; Neo DOS `BUDGET` (po uzoru na Amiga `STACK`).
- Srpski ugao: „Kućni budžet” kao ime prikaza u Domaru, sa trakom kao u kućnoj svesci troškova.
- Inspirisano: Genode kvote memorije i trgovina resursima između roditelja i deteta (Genode Labs, 2008 i dalje), Sculpt prikaz RAM-a i sposobnosti po komponenti (2018); Linux cgroups (2008) viđeno i u.

### 782 Kontrolna tabla preko celog ekrana (1.0, oko 1 č-m)

**Win+Shift+Esc** (usvojio vlasnik 16. decembra 2026; jedan Shift, bez Ctrl-a, pa se ne meša sa mekim resetom Ctrl+Win+Esc ni sa tvrdim resetom levi Shift + desni Shift + Esc, koji ima prednost kad su pritisnuta oba Shift-a) prebacuje na Kontrolnu tablu koju crta sam sistem, ne Sto: Mapa sistema, Domar, mreža, zvuk, *Ugasi*, *Restart* i Obnova *Vrati prethodnu verziju*. Radi i kad se Sto ili Traka zaglave, jer ne zavisi od njih. Isti taster vraća na Sto. Ovo je Domar u režimu preko celog ekrana, ne novi program.

- Gde: Neo meni › **Kontrolna tabla**; Domar **Prikaz › Preko celog ekrana**; taster Win+Shift+Esc; tri prsta (697) i dalje vode na restart, a ovo na pregled.
- Srpski ugao: zvuk prebacivanja po izboru je zvono iz stare telefonske centrale.
- Inspirisano: Sculpt Leitzentrale na F12 (Genode Labs, 2017 i dalje), Windows Ctrl+Alt+Del bezbedan ekran (Windows NT, 1993).

### 783 Čist start i Šta sam promenio (1.0, oko 1 č-m)

U meniju za start Neo loader-a (korak 757, spisak kao GRUB) nova stavka **Čist start**: Neo krene sa fabričkim podešavanjima u RAM-u, a tvoja podešavanja u `ENVARC:` ostanu netaknuta za sledeći put; za proveru da li je kvar u sistemu ili u tvom podešavanju. U Podešavanjima strana **Šta sam promenio**: spisak svake razlike od fabričkog, po programu, sa *Vrati ovo* pored svake i *Ponesi* (izvoz kao Neo recept iz koraka 358).

- Gde: meni za start (757) › *Neo, čist start*; Podešavanja › **Šta sam promenio** (i u pretrazi Podešavanja); Neo DOS `CHANGES`.
- Srpski ugao: na Čistom startu poruka „Kao nov, iz fabrike u Nišu” kao šala u Srbija temi (EI Niš), samo u toj temi.
- Inspirisano: Sculpt osnova bez stanja i fascikla `/config` na izabranoj particiji (Genode Labs, 2018), Amiga *No Startup-Sequence* u Early Startup meniju (Kickstart 2.0, 1990).

### 784 Izdavači i verzije po programu u Riznici (1.0, oko 1,5 č-m)

Riznica pokazuje **ko je izdao** svaki program (Neo, izvorni projekat, zajednica) i njegov potpis. Novi izdavač se dodaje samo njegovim ključem, uz jasno upozorenje, nikad preko naloga. Za svaki program Riznica čuva prethodnu verziju pored nove: **Koristi prethodnu verziju** vraća samo taj program, bez vraćanja celog sistema (to radi A/B Obnova). Ključevi se proveravaju kroz Sequoia-PGP, koji Pismo već koristi.

- Gde: Riznica u start meniju; u Riznici **Program › Verzije…** i **Riznica › Izdavači…**; desni klik na program › *Koristi prethodnu verziju*; Neo DOS `TREASURY VERSIONS`.
- Srpski ugao: izdavač **Srpska zajednica** za prevode i domaće programe, sa ključem koji se razmenjuje uživo na Amiga i Linux okupljanjima u Beogradu i Novom Sadu.
- Inspirisano: Genode depo sa više izdavača i OpenPGP potpisima (Genode 17.05, 2017), Sculpt izbor verzije pri pokretanju (2018), Sequoia u Goa SDK-u (2026); Flathub udaljeni izvori (2017) viđeno i u.

### 785 Neo pravi Neo (1.1, oko 3 č-m)

Application SDK iz 1.1 radi na samom Neou: Neo DOS `BUILD`, `RUN`, `TEST` prave, pokreću i testiraju Neo program bez drugog računara i bez virtuelne mašine; novi program se pojavi u Mapi sistema sa svojim rutama i budžetom. Prvi primer je mali program u Rust-u i u Neo BASIC-u.

- Gde: start meni › Programiranje › **Novi Neo program** (ikona čekića); u prozoru Neo DOS-a **Datoteka › Novi Neo program…**; Neo DOS `BUILD`.
- Srpski ugao: šablon prvog programa „Zdravo, Srbijo” na ćirilici i latinici.
- Inspirisano: Goa SDK na Sculpt OS-u (eksperimentalno 26.04, sa GCC, Git, Sequoia, Make i CMake u 26.10, 2026); Amiga razvoj na samoj Amigi (SAS/C, 1990-te).

## Šta ne uzimamo

| Sculpt | Zašto ne |
| --- | --- |
| Leitzentrale kao jedini način podešavanja | Neo je za decu, odrasle i profesionalce; graf je dodatak, obična Podešavanja ostaju glavna |
| Sopstveni Genode mikrokernel umesto seL4 | Odluka o kernelu ostaje odluka 0001 (seL4, NOVA otvorena); novi kernel pratimo, ne biramo ga ovde |
| Sve kao komponenta koju korisnik slaže sam | Neo dolazi složen; slaganje je za napredne, iza *Pogleda unutra* |
| PinePhone i MNT Reform slike | Van ciljeva Lite-a (x86_64, pa ARM Pi 5) |

## Procena

| Korak | Verzija | Oko |
| --- | --- | --- |
| 779 Mapa sistema | 1.0, grupa 5 | 2 č-m |
| 780 Daj samo ovo | 1.0, grupa 5 | 2 č-m |
| 781 Budžet po programu | 1.0, grupa 5 | 1,5 č-m |
| 782 Kontrolna tabla | 1.0, grupa 5 | 1 č-m |
| 783 Čist start i Šta sam promenio | 1.0, grupa 5 | 1 č-m |
| 784 Izdavači i verzije u Riznici | 1.0, grupa 5 | 1,5 č-m |
| 785 Neo pravi Neo | 1.1 | 3 č-m |
| **Ukupno** | | **1.0 oko 9 č-m, 1.1 oko 3 č-m** |

Zavisnosti: 779 do 781 su lakši posle prelaska Tvrđave na Genode (Genode daje graf, rute i kvote); pre toga se crtaju nad sopstvenim servisima Tvrđave. 780 se nadovezuje na 359, 783 na 757 i 358, 784 na Riznicu i Obnovu (279 do 280), 785 na Application SDK iz 1.1.

## Izvori

- [Sculpt OS 26.10, Genode vesti 2026](https://genode.org/news/2026)
- [Sculpt OS 26.04](https://genode.org/news/sculpt-os-release-26.04)
- [Sculpt OS preuzimanje i opis](https://genode.org/download/sculpt)
- [Phoronix: Sculpt OS 26.10](https://phoronix.com/news/Sculpt-OS-26.10)
