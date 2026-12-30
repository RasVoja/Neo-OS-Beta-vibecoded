# Instaler i drajveri: sa štapića na disk, i pravi drajveri

[English](INSTALLER.md) · **Srpski** · Plan, 28. novembar 2026.

**Gde smo danas:** instalera još nema. ISO je živi sistem i sam ništa ne upisuje na disk ([BUILD-ISO.sr.md](BUILD-ISO.sr.md), odeljak 6). Tvrđava već pokreće drajver tek kad nađe njegov uređaj (USB, NVMe, virtio, ulaz), ali ništa se ne preuzima niti ažurira. Ova strana planira oboje. Sve ovde je **[1.0]**: samo softver, na običnim x86_64 i ARM računarima.

## NBPOS Instaler [1.0]

Grafički instaler, pokreće se sa živog stola (*Instaliraj na ovaj računar*) ili iz menija pri pokretanju. Pet ekrana:

1. **Jezik i tastatura** (srpski latinica ili ćirilica, engleski UK ili US, ostali).
2. **Ovaj računar:** šta je pregled hardvera našao (procesor, grafika, diskovi, mreža, zvuk), sa zelenom, narandžastom ili crvenom oznakom za svaki deo: radi, radi uz drajver iz Riznice, još nije podržano. Ništa se ne instalira ako sam disk nije podržan.
3. **Gde:** slika svakog diska kao traka obojenih particija sa imenima, veličinama i onim što je na njima (Windows, Linux, podaci, slobodno). Tri izbora:
   - **Pored Windows-a** (podrazumevano kad se nađe Windows): koristi slobodan prostor, ili smanji particiju sa podacima koju korisnik izabere (nikad sistemsku Windows particiju), klizačem i sa veličinom koja ostaje svakoj;
   - **Ceo disk** (tek pošto se otkuca ime diska za potvrdu);
   - **Ručno:** uređivač particija (napravi, obriši, promeni veličinu, formatiraj, imenuj), isti alat kao kasniji program Diskovi.
4. **Plan:** po jedna obična rečenica za svaki korak (*Smanji „Podaci” sa 900 GB na 700 GB. Napravi „Neo” od 200 GB. Dodaj stavku za pokretanje „Neo Boing Platinum OS”*), i dugme **Uradi**. Pre toga se ništa ne upisuje.
5. **Gotovo:** napredak sa preostalim vremenom, pa *Ponovo pokreni*. Instaler čuva **zapis za vraćanje**: stavka za pokretanje i Neo particija mogu se kasnije ukloniti sa živog štapića, a Windows ostaje netaknut.

**Pravila, uvek:** nikad ne piši na sistemsku Windows particiju ni na njenu EFI sistemsku particiju (posebna mala Neo particija za fajlove za pokretanje kad god može); pokaži plan pre pisanja; traži ime diska pre nego što se išta obriše; vodi zapisnik koji korisnik može da pročita. Na referentnom PC-ju (ASUS WRX80, NVMe, Windows 11 pored) ovo je prvi put za testiranje. Korisnik nikad ne bira fajl sistem: NBPOS traži samo jednu slobodnu particiju, ili smanji poslednju i stane na kraj diska, a njegova particija u Windowsu ne dobija slovo ([FILESYSTEM.sr.md](FILESYSTEM.sr.md)).

**Inspirisano sa (platforma, godina):** Enhancer PartitionWizard (AmigaOS 4, 2010-te) i MorphOS instaler (od 2002) za jednostavan vođen stil (detalje treba proveriti); HDToolBox (AmigaOS, 1990) za prikaz diska kao particija sa imenima; GParted (2004) za uređivač; Ubuntu Ubiquity instaler (2006) i macOS Boot Camp Assistant (2006) za *pored drugog sistema* sa klizačem.

## Pregled hardvera i ponuda drajvera [1.0]

Pri prvom pokretanju (i iz Podešavanja › Ovaj računar u svako doba) NBPOS navodi svaki **PCI i USB uređaj** i svaki ACPI uređaj koji može da pročita, i poredi ih sa lokalnom tabelom poznatih uređaja:

- **Radi:** drajver Tvrđave ili Linux kutije je već u slici sistema.
- **Treba drajver ili firmver iz Riznice:** na primer firmver za Wi-Fi, GuC i HuC firmver za Intel Arc karticu ili drajver za štampač. NBPOS pokaže ime uređaja, ime drajvera, **na čemu je zasnovan, licencu i izvor**, i veličinu, pa pita. Samo potpisani paketi; ista provera potpisa kao za Obnovu; drajver se jednim klikom može ponovo ukloniti.
- **Ažuriranja firmvera uređaja** (SSD, dok, tastatura, BIOS gde ih proizvođač objavljuje) nude se preko **fwupd i LVFS**, nikad nasilno, uz napomenu da laptop bude na struji.
- **Još nije podržano:** navedeno pošteno, sa vezom za prijavu ([REAL-PC-TEST.sr.md](REAL-PC-TEST.sr.md)), da ga sledeće izdanje doda.
- **Bez interneta:** živi štapić nosi najčešći firmver, pa Wi-Fi često radi i pre nego što ima mreže.

Brava prikazuje svako preuzimanje; ništa se ne šalje o tvom hardveru osim ako izabereš *Pošalji ovaj spisak* da pomogneš projektu.

**Inspirisano sa (platforma, godina):** Windows Update koji nudi drajvere za uređaje (Windows 98, 1998, i od Windows Viste); Ubuntu *Dodatni drajveri* (2008) i njegov hardware enablement stack; fwupd i Linux Vendor Firmware Service (2015); spisak hardvera u Haiku-ovom *O ovom sistemu*; AmigaOS `DEVS:` gde je svaki drajver jedan vidljiv fajl.

## Demo i video

`docs/html/sr/demo/neo-instaler.html` (EN: `neo-installer.html`) i video od 0:45 `docs/video/sr/NBPOS-instaler-kit-sr.mp4` (EN: `NBPOS-installer-kit-en.mp4`), sa oznakom „plan, još nije kodirano”; zajedno sa [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md).

## Koraci kodiranja i procena

Posle koraka 228 ([LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md)):

| Korak | Posao |
| --- | --- |
| 229 | Pregled hardvera: spiskovi PCI, USB i ACPI uređaja, tabela poznatih uređaja, strana Ovaj računar sa zelenim, narandžastim i crvenim oznakama |
| 230 | Mašina za particije: čitanje GPT i MBR, pravljenje, promena veličine (smanjivanje NTFS-a preko ntfsresize u Linux kutiji), formatiranje FAT32 i Neo fajl sistema; QEMU test sa slikom diska nalik Windows-u |
| 231 | Ekrani Instalera, rečenice plana, zapis za vraćanje, stavka za pokretanje (UEFI) |
| 232 | Ponude drajvera i firmvera iz Riznice, fwupd i LVFS, uklanjanje drajvera, *Pošalji ovaj spisak* |

Oko **10 čovek-meseci**: pregled hardvera 2, mašina za particije 3, ekrani instalera i vraćanje 3, ponude drajvera 2. Faza 1 iz [BUILD-ISO.sr.md](BUILD-ISO.sr.md) (ručni dual boot) ostaje način za testiranje pre koraka 231.

**Urađeno do sada (11. decembar 2026, prvi delovi):** 229 `HWCHECK` (Neo › *Ovaj računar*: svaki PCI uređaj sa *[OK]*, *[??]* ili *[NE]*, sa tabelom poznatih uređaja koja imenuje Intel VMD/RST, koji krije NVMe diskove, Arc, Realtek LAN, Wi-Fi firmver); 230 `PART` (čita GPT i MBR, disk kao traka sa slobodnim prostorom; nikad ne piše); 231 `INSTALL PLAN` (plan rečenicama i zapis za vraćanje, proba u `RAM:`; `INSTALL PLAN WHOLE <disk>` samo sa imenom diska; Neo nikad sam ne smanjuje Windows particiju); 232 `DRIVERS` (šta kome treba, osnova, licenca, izvor, veličina; `DRIVERS SAVE` je *Pošalji ovaj spisak*). Deo koji piše (pravljenje particije, `\EFI\neo\`, UEFI stavka) je sledeći.

**Jedinstvena funkcija 20** ([UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md)): instaler pokazuje ceo plan običnim rečenicama i čuva zapis za vraćanje koji uklanja samo ono što je dodao.

## Dual boot sa Windowsom i Linuxom, bez F11 (korak 673, 11. decembar 2026)

Vlasnik je pitao (11. decembar 2026): *"Maksimalna podrška dual bootu sa Windowsom i Linuxom. Sa Linuxom je lako, GRUB obično prepozna. Windows 11 ne dozvoljava GRUB rewrite, da li je moguće dodati se u njegov boot meni, da ne bude Select Boot from BIOS/F11?"*

**Stanje: kodirani prvi delovi, JOŠ NIJE PROVERENO na pravom računaru sa Windowsom 10 ili Windowsom 11** (vlasnik, 11. decembar 2026: označiti dok se ne proveri). QEMU testovi pokazuju samo da Neo nalazi Windows boot menadžer i piše skriptu.

**Šta važi za Windows boot menadžer** (provereno 11. decembra 2026):

- Na UEFI-ju Windows nikad ne traži da GRUB piše preko njegovih fajlova: svaki sistem ima svoj folder na EFI particiji (`\EFI\Microsoft\`, `\EFI\ubuntu\`, `\EFI\neo\`), a firmver čuva spisak stavki za pokretanje i njihov red. Neo nikad ne dira `\EFI\Microsoft\`.
- Windows Boot Manager *može* da prikaže loader koji nije Windows: `bcdedit /copy {bootmgr} /d "Neo Boing Platinum OS"`, pa `bcdedit /set {id} path \EFI\neo\grubx64.efi` i `bcdedit /displayorder {id} /addlast`. **To radi samo sa isključenim Secure Boot-om**: sa uključenim, Windows Boot Manager pokreće samo loadere potpisane za Windows, pa odbija loader kao kod Linuxa (shim ili GRUB, greška 0xc0000428). Windows 11 računari dolaze sa uključenim Secure Boot-om.
- `bcdedit` menja i **firmverov** spisak (`{fwbootmgr}`): doda stavku, promeni red i postavi **bootsequence**, izbor samo za sledeći start. To radi i sa uključenim Secure Boot-om.

**Zato Neo nudi tri načina, i sam bira:**

| Način | Secure Boot | Šta korisnik vidi |
| --- | --- | --- |
| 1. Neo prvi u firmverovom redu; Neo GRUB meni nudi **Windows** (pokreće `bootmgfw.efi`, koji je potpisan, pa radi i sa Secure Boot-om) i Linux | uključen ili ne | Neo meni 1 sekundu, pa Neo; *Windows* je jedna strelica dalje |
| 2. Neo u **Windows boot meniju** (`bcdedit`, plavi ekran *Choose an operating system*) | samo isključen | Windowsov meni, 5 sekundi, sa *Neo Boing Platinum OS* |
| 3. **Restartuj u Neo** iz Windowsa: `bcdedit /set {fwbootmgr} bootsequence {neo}` pa restart | uključen ili ne | jedan klik u Windowsu, računar jednom pokrene Neo, Windows ostaje podrazumevan |

**Kodirano sada:**

- GRUB meni običnog ISO-a (od 30. decembra 2026 bez reda za Windows: Windows pokrenut odatle je tražio BitLocker ključ; koristi F11 ili red za podešavanja firmvera) ima **Linux: Ubuntu / Debian / Fedora (on this PC's disk)** kad nađe njihove loadere, i **UEFI firmware settings (BIOS)**, pa F11 ne treba ni sa stika (samo UEFI). Lanac Secure Boot slike (shim, Neo loader) nije menjan.
- `DUALBOOT` kaže šta EFI particija pokreće (Windows Boot Manager, Linux loaderi po folderu, Neo) i tri načina.
- `DUALBOOT SCRIPT` piše `neo-dual-boot.cmd` (na USB0: ili DH0:): pokrenuta kao administrator u Windowsu, proverava Secure Boot (`Confirm-SecureBootUEFI`) i bira način 2 (isključen) ili 1 + 3 (uključen); `neo-dual-boot.cmd restart` jednom restartuje u Neo; `neo-dual-boot.cmd remove` uklanja stavku. Odbija da radi dok Neo fajlovi nisu u `\EFI\neo\`, gde ih stavlja deo Instalera koji piše (korak 231, sledeći).
- **Deo je instalacije** (vlasnik, 11. decembar 2026): `INSTALL PLAN` ima red *Dodaj Neo u Windows boot meni* kad god je Windows na disku, a zapis za vraćanje ga uklanja; `DUALBOOT SCRIPT` je isto to ručno.
- Linux: GRUB-ov os-prober nalazi Neo kad je Neo na disku; Neo meni nudi Linux.

**Sledeće (za 1.0):** deo Instalera koji piše (vlasnik, 11. decembar 2026: *ubaci instalaciju u kodiranje čim bude moguće*): Neo particija u slobodnom prostoru, `\EFI\neo\`, UEFI stavka za pokretanje (UEFI runtime servisi iz Tvrđave), i pri svakom startu provera da Windows posle ažuriranja nije pomerio Neo sa prvog mesta, sa popravkom jednim klikom. Zatim test na vlasnikovom WRX80 sa Windowsom 11 (REAL-PC-TEST 4ao) i na računaru sa Windowsom 10.

**Inspirisano (platforma, godina):** EasyBCD (NeoSmart, 2006), Windows `bcdedit` i `{fwbootmgr}` (Windows Vista, 2007; UEFI od Windowsa 8, 2012), Boot Camp restart *Startup Disk* (macOS, 2006), rEFInd (2012), GRUB os-prober (2000-te).

## Deo koji piše: `INSTALL DO`, UEFI stavka, start sa diska, `INSTALL UNDO` (koraci 674 do 683, 11. decembar 2026)

**Stanje: kodirano i provereno u QEMU (UEFI, sa i bez Secure Boot-a); JOŠ NIJE PROVERENO na pravom računaru ni sa pravim Windowsom 10 ili 11** (REAL-PC-TEST 4ap).

| Komanda | Šta radi |
| --- | --- |
| `INSTALL DO <disk>` | plan iz `INSTALL PLAN`, izvršen tek kad se otkuca ime diska: Neo particija u slobodnom prostoru, Neo fajlovi u `\EFI\neo\`, UEFI stavka (druga, posle Windows-a, kad je Windows Boot Manager prvi: Windows ostaje podrazumevan; prva na disku bez Windows-a), traka napretka u šest koraka, pa sve pročitano nazad |
| `INSTALL CHECK` | tabele, Neo particija, svaki fajl prema ovom sistemu (SHA-256), `neo.cfg`, UEFI stavka |
| `INSTALL UNDO <disk>` | uklanja samo ono što je dodato; sa stika, nikad iz instaliranog Nea |
| `DUALBOOT LIST` | spisak za pokretanje samog firmvera |
| `DUALBOOT WINDOWS` | jednom restartuje u Windows (`BootNext`) |
| `DUALBOOT FIRST NEO` ili `WINDOWS` | koji sistem firmver sam pokreće |

**Šta gde ide:**

| Mesto | Šta |
| --- | --- |
| Nova GPT particija *Neo*, tip `B0C8A6E2-6E65-4F00-8A1B-4E424F534C54` | DH0: instaliranog Nea (Neo disk; Windows joj ne daje slovo) |
| `\EFI\neo\` na EFI particiji | `grubx64.efi` (Neo loader), `fortress`, `bootfs.tar`, `neo.cfg` (`neo.root=<GUID>`), `undo.txt`, `gpt-before.bin`, `neo-dual-boot.cmd`; sa Secure Boot-om i `shimx64.efi`, `mmx64.efi`, `neo-secure-boot.der` |
| Spisak firmvera | `Boot####` *Neo Boing Platinum OS*, pokreće `\EFI\neo\shimx64.efi` (Secure Boot) ili `\EFI\neo\grubx64.efi`, prvi u `BootOrder` |

**Bezbednost:** kernel još jednom proverava plan pre pisanja; disk računara je samo za čitanje osim bajtova ovog plana (tabele, nova particija, EFI particija), pa se Windows particije ne mogu zapisati ni greškom u kodu; rezervna tabela se piše pre glavne; ništa od Windowsa (`\EFI\Microsoft\`, njegove particije) se ne menja.

**BitLocker:** kad se Windows pokrene preko drugog loadera (stavka *Windows* menija za start; od koraka 757 više ne u Neo meniju na radnom stolu), menja se ono što TPM meri, pa BitLocker jednom može da traži ključ za oporavak. Drži ključ pri ruci, ili ostavi Windows prvi (`DUALBOOT FIRST WINDOWS`) i Neo pokreći tasterom firmvera ili sa `neo-dual-boot.cmd restart`.

**Sledeće:** ceo disk i MBR diskovi, AHCI (SATA) diskovi, Neo ostaje prvi posle Windows ažuriranja uz popravku jednim klikom, instalater kao prozor na radnom stolu.

**Inspirisano (platforma, godina):** Haiku Installer (2000-te), Ubuntu *Install alongside* (2009), GPT fdisk (2009), efibootmgr (Linux, 2001), `bcdedit` (Windows Vista, 2007), rEFInd (2012), Boot Camp (macOS, 2006).

## SATA diskovi, ceo prazan disk, `DUALBOOT KEEP` i `INSTALL UPDATE` (koraci 684 do 688, 11. decembar 2026)

- **SATA diskovi** (684, 685): `PART` i `MOUNT` pokazuju `SATA0`, `SATA1`...; `INSTALL DO SATA0` instalira tamo kao na NVMe disk, a instalirani Neo nalazi svoju particiju na bilo kom.
- **Ceo prazan disk** (686): `INSTALL PLAN WHOLE <disk>`, pa `INSTALL DO WHOLE <disk>`. Samo disk bez particija: Neo pravi novi GPT, EFI particiju (512 MiB, FAT32) i Neo particiju. Disk sa particijama se odbija; obriši ih sam pre toga (Windows Upravljanje diskovima ili gdisk).
- **Neo ostaje prvi** (687): `DUALBOOT KEEP ON`; svaki start vraća Neo na vrh spiska firmvera ako ga je Windows pomerio.
- **Osvežavanje u mestu** (688): pokreni noviji ISO ili Secure Boot sliku sa stika, pa `INSTALL UPDATE NVMe` (ili `SATA0`). Menja se samo `\EFI\neo\`; tvoji fajlovi na DH0: i particije ostaju. Nema nove instalacije za svaki novi ISO.
- Još nije provereno na pravom računaru.

## Obnova na Grunch način: jedan prozor, jedno dugme (dodato 29. novembra 2026)

Obnova (potpisana A/B ažuriranja sa povratkom jednim klikom) već postoji u planu. Ovo joj daje lice koje svako može da koristi:

- **Jedan prozor, jedno dugme.** Obnova pokazuje *Šta je novo* kao kratak spisak jednostavnim rečima za svaki deo (*Pregledač: stranice sa videom kreću brže*; *Tvrđava: ispravka za USB habove*), grupisano u **Sistem**, **Programi** i **Drajveri**, a svaki red može da se otvori za ceo spisak izmena i izvor. Ispod jedno dugme: **Ažuriraj**. Ništa drugo ne moraš da biraš, osim ako otvoriš *Detalji*, gde svaki program može da se zadrži.
- **Izvorni projekti i Neo zajedno.** Mnogi delovi dolaze iz izvornih projekata (Mesa, Linux kod drajvera, WebKit, Piper, gThumb). Obnova sama prati njihova izdanja, dodaje Neo zakrpe, gradi ih i testira na Neo serverima za gradnju (ponovljivo, potpisano) i nudi ih kao jedno ažuriranje; nikad ne juriš više izvora.
- **Samo ono što je promenjeno.** Ažuriranja su **diferencijalna**: preuzimaju se samo promenjeni blokovi slike sistema (statičke delte po uzoru na OSTree ili zchunk), pa je mala ispravka nekoliko megabajta, i na Raspberry Pi-ju sa sporom vezom. Cela slika ostaje dostupna za svežu kopiju.
- **Tvoja podešavanja ostaju.** Novi sistem kreće sa netaknutim `ENVARC:` ([ADVANCED.sr.md](ADVANCED.sr.md), X17); ako nešto krene naopako, *Vrati nazad* jednim klikom vraća prethodni sistem.

**Inspirisano (platforma, godina):** Grunch, MorphOS alat za ažuriranje programa sa spiskom izmena i jednim dugmetom (MorphOS, oko 2012; autora i godinu treba proveriti); OSTree statičke delte (2012) i zchunk (2018) za diferencijalno preuzimanje; ChromeOS A/B ažuriranja (2010-e).

### Koraci kodiranja za prozor Obnove

Posle koraka 278 ([ADVANCED.sr.md](ADVANCED.sr.md)):

| Korak | Posao |
| --- | --- |
| 279 | Prozor Obnove: *Šta je novo* jednostavnim rečima po Sistemu, Programima i Drajverima, jedno dugme *Ažuriraj*, *Detalji* sa zadržavanjem po programu, *Vrati nazad*; tok izvornih izdanja sa Neo zakrpama na serverima za gradnju |
| 280 | Diferencijalna ažuriranja: delte blokova slike sistema, nastavak posle prekinute veze, test koji u QEMU-u ažurira staru sliku u novu |

Oko **4 čovek-meseca**: prozor Obnove i tok izvornih izdanja 2, diferencijalna ažuriranja 2.

## Neo for Retro PC: stariji procesori i grafika (dodato 29. novembra 2026)

Neo Revive već pokreće NBPOS sa štapića na starim 64-bitnim računarima (otprilike od 2012). **Neo for Retro PC** ide dalje unazad, uz poštenu granicu tamo gde mora da stane. Sve je **[1.0]**.

**Minimum (apsolutni, odlučeno 29. novembra 2026):** **AMD Athlon 64 X2 ili Intel Core 2** (2005–2006, dva jezgra), ili **ARMv8-A** (AArch64) ploča od Pi 3 naviše; grafika sa **OpenGL 2.1**, ili bez nje (softversko crtanje); 4 GB memorije (sa 2 GB se samo pokreće Sto sa štapića). Cela tabela Minimum / Optimalno / Maksimum, tri generacije klasa i najbrže skladište svake generacije su u [REQUIREMENTS.sr.md](REQUIREMENTS.sr.md).

| Profil | Procesori | Šta NBPOS radi |
|---|---|---|
| **Rani x86_64 (možda se pokrene, nije podržano)** | Jednojezgarni AMD Athlon 64 i Opteron (od 2003), Intel Pentium 4 i Pentium D sa EM64T (od 2004) | Osnovni build (x86-64 nivo 1) možda krene, efekti isključeni; ispod minimuma, ne testira se, greške nađene samo tu ne popravljaju se prve |
| **Minimum: dvojezgarni x86_64** | AMD Athlon 64 X2 (2005), Intel Core 2 Duo (2006) | Osnovni build, efekti isključeni, Sto na 1024 x 768 ili 1920 x 1080, programi Linux kutije jedan ili dva odjednom |
| **Klasa Core 2** | Intel Core 2 (od 2006, SSE4.1 od 2007), AMD Phenom | Build podešen za SSSE3 i SSE4.1 gde ih čip ima, laki efekti |
| **Stariji ARM** | Raspberry Pi 3 i 4 (Cortex-A53, A72), ploče sa Allwinner H5 i H6, ploče sa Rockchip RK3399 | AArch64 build sa device tree-jem ploče, efekti isključeni na Pi 3. **Netestirano:** ARM build ima poznat, nepopravljen kernel panic i još nema ARM testera ([REAL-PC-TEST.sr.md](REAL-PC-TEST.sr.md)) |

AutoTune ([ADVANCED.sr.md](ADVANCED.sr.md), X18) pri instalaciji bira pravi build čitajući procesor (`cpuid` na x86, ID registri na ARM-u); korisnik nikad ne mora da bira.

**Gde mora da stane:** **Cyrix 6x86MX i MII**, **Pentium III** i 32-bitni **Pentium 4** su 32-bitni procesori bez x86_64 (i bez SSE2, osim Pentiuma 4). NBPOS kernel je samo 64-bitni, pa **ne mogu da ga pokrenu**. Za njih postoji ideja, ne obećanje: posebno malo izdanje *Neo Retro i686* sa Neo DOS-om i jednostavnim Stolom, samo ako ga preuzmu volonteri. Do tada takav računar može da koristi Neo DOS kroz `SSH:` ili Razgovor sa drugog NBPOS računara.

**Grafika na starim karticama:** put kompatibilnosti Neo RTG-a, OpenGL 2.1 (i 1.2) za Intel GMA (klasa X3100 i novije), ATI Radeon X1000 i NVIDIA GeForce 6 i 7 kroz Mesa, softversko crtanje kao poslednja rezerva ([GRAPHICS.sr.md](GRAPHICS.sr.md)).

**Inspirisano (platforma, godina):** Amithlon (Haage & Partner, 2002), AmigaOS na običnim x86 računarima iznad malog Linuxa za hardver; Amigina navika da jedan sistem radi na svakoj Amigi od A500 do A4000 sa karticama ubrzivača (Commodore, 1985 do 1994).

### Najstariji x86-64 računar: minimum, preporučeno, cilj

**Pitanje (29. novembar 2026):** koji je prvi 64-bitni računar koji NBPOS može da podrži, kad P6 procesori (Pentium Pro, II i III), 3dfx Voodoo kartice i AGP, a danas čak i običan PCI, više nisu opcija?

**Odgovor (Vojinova odluka, 29. novembar 2026): podržani minimum je dvojezgarni x86-64 procesor, AMD Athlon 64 X2 (2005) ili Intel Core 2 (2006).** Prvi jednojezgarni x86-64 čipovi (2003 do 2005) mogu da pokrenu NBPOS, ali nisu podržani: niko ne testira na njima i greške koje se javljaju samo tamo ne popravljaju se prve. NBPOS kernel je samo 64-bitni i gradi se za običan cilj `x86_64-unknown-none`, koji u samom kernelu ne koristi SSE ni AVX ([BUILD-ISO.sr.md](BUILD-ISO.sr.md)), pa ga tehnički može pokrenuti svaki čip sa x86-64 (nivo 1). SSE2 je deo svakog x86-64 čipa, pa osnovni programi mogu da računaju na njega.

| | **Može da se pokrene, nije podržano** | **Minimum (podržano)** | **Preporučeno** | **Cilj (za šta podešavamo)** |
| --- | --- | --- | --- | --- |
| Procesor | AMD Opteron (april 2003) i Athlon 64 (septembar 2003); Intel Xeon *Nocona* sa EM64T (2004); Pentium 4 6xx i 5x1 i Pentium D sa EM64T (2005) | Dva jezgra: AMD Athlon 64 X2 (2005), Intel Core 2 Duo (2006) | Otprilike 2012 ili noviji, x86-64 nivo 2 (SSE4.2, POPCNT), četiri jezgra | AMD Zen 2 (Ryzen 3000, 2019) ili Intel Core 10. generacije (2020); test mašina je Threadripper PRO 3945WX |
| Memorija | 2 GB (samo Sto) | 4 GB (Sto i Linux kutija) | 8 GB | 16 GB ili više |
| Firmver | BIOS ili UEFI (hibridni GRUB ISO se podiže na oba) | BIOS ili UEFI, ACPI sa APIC tabelom (MADT) | UEFI sa GOP-om | UEFI sa GOP-om, Secure Boot po želji ([SECURE-BOOT.sr.md](SECURE-BOOT.sr.md)) |
| Skladište | nije potrebno: NBPOS radi sa USB ključa u memoriji | SATA u **AHCI** režimu, ili NVMe | SATA SSD ili NVMe | NVMe |
| USB i tastatura | PS/2, ili USB tastatura kroz emulaciju u firmveru | isto | USB 3 (xHCI) | USB 3 (xHCI) |
| Grafika | samo okvir iz pokretanja (VESA BIOS ili UEFI GOP), 800 x 600 ili 1024 x 768, bez ubrzanja | PCI Express kartica sa Mesa OpenGL 2.1 drajverom: NVIDIA GeForce 6 i 7, ATI Radeon X1000, Intel GMA X3100 i novije | Vulkan kroz Mesa (Intel HD 4000 i noviji, AMD GCN, NVIDIA kroz NVK) | Vulkan 1.4, 1920 x 1080 ili prirodna rezolucija; test kartica je Intel Arc B580 |
| Sto | efekti isključeni, jedan ili dva programa | laki efekti | puni efekti | sve, više monitora |

**Pošteno o današnjem kodu** (prve dve kolone su ono što dizajn dozvoljava; ovo su rupe u kernelu na koraku 136):

- Instalacija na disk danas traži **NVMe**. Drajver za **AHCI** (SATA) je u planu ([HANDOFF.sr.md](HANDOFF.sr.md), stavka 5); do tada stari računar pokreće NBPOS sa USB ključa. Neke Intel ploče iz doba Core 2 (podržani minimum) sa običnim ICH7 čipom uopšte nemaju AHCI režim, samo IDE (za proveru po ploči); njima će trebati podrška za IDE ili USB ključ.
- USB je danas **samo xHCI (USB 3)**. Na starijim pločama (UHCI, OHCI i EHCI, otprilike pre 2010) USB tastatura radi samo ako firmver glumi PS/2 tastaturu, što većina BIOS-a radi (*USB legacy support*). Drajveri za EHCI i UHCI su kasniji korak.
- Firmver koji pokreće procesore u **x2APIC** režimu još nije podržan; to se tiče velikih novih mašina, ne starih.
- Pazite na **32-bitne dvojnike** iz istih godina: Pentium M, Core Solo i Core Duo (*Yonah*, 2006) i prvi Atomi za netbukove (N270, N280) nemaju x86-64 i ne mogu da pokrenu NBPOS. Rani Celeron D i Sempron čipovi se razlikuju po modelu; AutoTune čita `cpuid` i kaže to u jednoj rečenici.

**Nije cilj, i zašto:** P6 procesori (Pentium Pro 1995, Pentium II, Pentium III), AMD K6, Cyrix 6x86 i MII, VIA C3 i 32-bitni Pentium 4 nemaju x86-64 režim. 3dfx Voodoo kartice (1996 do 2000), AGP i obična PCI grafika **nemaju posebnu podršku** u NBPOS-u: ako takva kartica stoji u 64-bitnom računaru i njen BIOS nudi VESA režime, Sto crta na njenom okviru kao na svakoj drugoj kartici, bez ubrzanja ([GRAPHICS.sr.md](GRAPHICS.sr.md)). Glide igre su posebna priča: rade u Arkadi kroz Glide omotač, ne na Voodoo kartici.

**Inspirisano:** nivoi x86-64 mikroarhitekture (AMD, Intel, Red Hat i SUSE u x86-64 psABI, 2020), koji tačno imenuju koje instrukcije svaki build sme da koristi; Debianova navika da u napomenama izdanja imenuje najstariji podržani procesor.

### Koraci kodiranja za Neo for Retro PC

Posle koraka 336 ([GRAPHICS.sr.md](GRAPHICS.sr.md)):

| Korak | Posao |
| --- | --- |
| 337 | Profili procesora: osnovni build x86-64 nivo 1, build podešen za Core 2 i AArch64 build za starije ploče; prepoznavanje kroz `cpuid` i ID registre u AutoTune-u; poštena poruka na 32-bitnom procesoru („ovaj računar je 32-bitni; NBPOS traži x86_64“), i za 32-bitne dvojnike (Pentium M, Core Duo, Atom N270); **prvi deo kodiran** (runda 13, 24. decembar 2026: `CPU FIT`, REAL-PC-TEST 4ch) |
| 338 | Stara grafika i stare ploče: put OpenGL 2.1 testiran u QEMU-u i na GeForce 6/7 ili Radeon X1000 kartici kad je tester ima; BIOS pokretanje zadržano; device tree za Pi 3/4, H5, H6 i RK3399 označen kao netestiran; lista proverenih računara u [REAL-PC-TEST.sr.md](REAL-PC-TEST.sr.md); tabela minimum, preporučeno i cilj gore ažurirana posle svakog izveštaja sa pravog računara. Prava upotreba računara iz 2005. do 2008. traži i AHCI drajver i USB 2 (EHCI) i USB 1 (UHCI, OHCI) tastature, koji dolaze sa drajverima za svakodnevnu upotrebu ([HANDOFF.sr.md](HANDOFF.sr.md), stavka 5) |

Oko **4 čovek-meseca**: buildovi i prepoznavanje 2, stara grafika i ploče 2. Izdanje *Neo Retro i686* nije u proceni.

Vidi i [BUILD-ISO.sr.md](BUILD-ISO.sr.md), [SECURE-BOOT.sr.md](SECURE-BOOT.sr.md), [TEST-MACHINES.sr.md](TEST-MACHINES.sr.md), [FEATURES.sr.md](FEATURES.sr.md).

- **Windows ostaje podrazumevan** (popravka iz S-162): pored Windows-a Neo UEFI stavka ide druga; Neo pokrećeš iz menija firmvera (F11 na ASRock i ASUS pločama) ili ga činiš podrazumevanim sa `DUALBOOT FIRST NEO` (`DUALBOOT FIRST WINDOWS` vraća). Meni Neo loader-a: čist ekran, 10 sekundi odbrojavanja na ekranu, bilo koji taster ga zaustavlja. Od koraka 757 (16. decembar 2026) to je spisak kao u GRUB-u: svetla traka na izabranoj stavci, strelice gore i dole, Home i End je pomeraju, Enter pokreće, tasteri sa brojevima i dalje odmah pokreću stavku; stavke su Neo, Neo samo tekst, samoprovera pri startu, Neo sa restartom kroz BIOS, Windows (kad je na disku) i UEFI podešavanja firmvera.

- **Fajl za osvežavanje** (korak 690): kopiraj `neo-update.tar` na FAT32 ili exFAT fleš, pokreni instalirani Neo, utakni fleš i otkucaj `INSTALL UPDATE NVME FROM USB0:neo-update.tar` (`MOUNT` pokazuje fleš). Svaki fajl se proverava po SHA-256 pre bilo kakvog upisa. Prvi put instalirani Neo mora već da zna ovu komandu: osveži ga jednom sa S-163 stika (`INSTALL UPDATE NVME`).
