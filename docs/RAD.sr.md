# RAD: u osnovnoj verziji

[English](RAD.md) · **Srpski** · Plan, 27. novembar 2026.

`RAD:` je brzi disk u memoriji koji čuva sadržaj preko restarta („Radni sto” u Lako režimu). Vlasnik je odlučio da pripada **osnovnoj Lite verziji**, ne concept artu. Ova strana ga deli na nivoe koje softver može da isporuči na običnom x86_64 PC-ju ili ARM ploči.

| Nivo | Šta | Traži | Stanje |
| --- | --- | --- | --- |
| 1 | `RAM:` i `RAD:` kao volumeni u memoriji u Neo DOS-u i Ormaru; svaki blok ima kontrolni zbir, oštećen volumen se ne montira i poruka objašnjava zašto | servis za blokove u memoriji, servis fajl sistema | **urađeno** (30.11.2026: u memoriji kernela, CRC-32 po fajlu, zasad do 64 MiB svaki; `AVAIL RAM:`/`RAD:`, `MEM`) |
| 2 | „Sačuvaj RAD: pri gašenju”: sadržaj se upisuje na disk (sažeto) i vraća pri sledećem paljenju | drajver za upis na disk (NVMe ili AHCI), koji još ne postoji | blokirano |
| 3 | **Preživljava restart koji Neo sam pokrene** (restart posle ažuriranja, „Restartuj” u meniju): Fortress čuva rezervisan region, vraća se na svoju ulaznu tačku bez resetovanja memorije od strane firmvera, nalazi region po zaglavlju i proverava ga | rezervisan region iz mape memorije, put restarta koji ponovo inicijalizuje uređaje (xHCI i druge), proba u QEMU-u | **prvi deo urađen** (3.12.2026, x86_64): pri Neo-ovom restartu fajlovi idu u prozor RAM-a (vrh RAM-a ispod 1 GiB, minus 32 MiB), koji se ponovo nalazi po zaglavlju sa CRC-32; topli reset PC-ja ponovo inicijalizuje uređaje; vidi *Nivo 3 kako je urađen* |

**Šta običan PC ne može da obeća:** hardverski reset ili isključenje struje može da obriše memoriju, a ne mora; odlučuje firmver. Zato se nivo 3 obećava samo za restarte koje Neo sam izvodi. Za sve ostalo važi nivo 2, ili iskrena poruka.

## Podešavanja

- Veličina: deo memorije, podesiv. Predlog je jedna osmina RAM-a podrazumevano (4 GB na PC-ju sa 32 GB, 1 GB na Raspberry Pi 5 sa 8 GB); memoriju troše samo fajlovi koje drži.
- Dinamički (vlasnik, 30.11.2026): i `RAM:` i `RAD:` rastu i smanjuju se sa fajlovima i uzimaju se iz slobodnog RAM-a; granica je podešavanje u ENV: (`SETENV SAVE rad-max 1/8`). Merač i `MEM` to pokazuju kao zauzeto, kao stariji Windows keš, ali ubrzava rad. Za nivo 3 rezerviše se samo zauzeti deo i mala rezerva.
- Uloge (vlasnik, 30.11.2026): `RAM:` je korisnikov radni disk (nestaje na restartu); `RAD:` je zaštićen za sistem, dokumente i ENVARC:. Korisnik može privremeno da kopira fajl u `RAD:` i da ga vrati.
- Oznake Brave važe. Bez hardverskog skladišta ključeva, fajlovi sa oznakom Lično ne drže u `RAD:` osim ako je šifrovan lozinkom.
- Podizanje sistema sa njega, kao na Amigi, za brze probe slika.

## Nivo 3 kako je urađen (3. decembar 2026)

- **Gde:** prozor do 64 MiB na istoj adresi pri svakom paljenju istog PC-ja: vrh RAM-a ispod 1 GiB, minus 32 MiB ostavljenih za ono što boot loader stavi na vrh RAM-a. Između restarta to je obična slobodna memorija; zauzima se samo deo koji fajlovima treba, i to tek pri restartu (vlasnikovo pravilo: rezerviše se samo korišćeni deo).
- **Pri restartu** (Neo meni *Restartuj*, Neo DOS `RESTART`, Ctrl+Alt+Del, Shift+Alt+Alt): tik pre toplog reseta Fortress tamo upiše svaki fajl iz `RAD:` (ime, vreme, bajtove i sopstveni CRC-32 fajla), pa zaglavlje (`NEORAD3`, verzija, broj fajlova, dužina, CRC-32 celine), isprazni keš (`WBINVD`) i kaže `RAD: kept 2 files (9 bytes) for the restart.` Nikad ne čeka na bravu: ako su `RAD:` ili memorija zauzeti, kaže to i ipak restartuje.
- **Pri sledećem paljenju,** pre nego što alokator okvira bilo šta podeli, prozor se proveri; kopija se odvoji, vrati u `RAD:` uz proveru kontrolnog zbira svakog fajla, oznaka se obriše (kasnije gašenje koje sačuva memoriju ne vraća stare fajlove) i memorija se vrati: `RAD: came back after the restart: 2 files, 9 bytes.`
- **Iskrene poruke:** oštećena kopija (`...is damaged (checksum), so RAD: starts empty.`), oštećeni fajlovi izostavljeni jedan po jedan, kopija ispod podataka boot loadera, fajlovi koji nisu stali.
- **Još ne:** ARM (tamo još nema restarta), skok nazad na ulaz kernela bez firmvera stigao je 10. decembra 2026 (vidi *Topli restart* ispod); privatni fajlovi, podizanje slike kernela sa `RAD:` (za brze probe slika).
- **`ENVARC:` na `RAD:`:** na PC-ju bez Neo diska DH0: je u memoriji; tada se svaki `SETENV SAVE` čuva i u `RAD:envarc/` (a `UNSETENV SAVE` ga i odatle briše). Pri pokretanju Neo DOS ih vraća u `DH0:envarc/` pre nego što se ENV: učita (`ENVARC: 2 settings came back from RAD: (kept over the restart)`), a boot ekran iz njih uzima izgled. Tako izgled, tura i ostala podešavanja traju posle restarta (ne posle gašenja) na ISO-u.
- **Podizanje sa `RAD:`:** ako `RAD:` ima `s/startup-sequence`, Neo DOS ga pokreće na startu, posle onog sa DH0: (`Running RAD:s/startup-sequence`), kao Amiga podignuta sa RAD:.
- Kod: `fortress/src/radkeep.rs`; alokator okvira `claim` i `release`; `SpinLock::try_lock`; Neo DOS `envarc_on_rad`, `envarc_from_rad`.

## Topli restart (kexec) i RAD: na disku (10. decembar 2026, korak 616)

Vlasnikov WRX80 (registrovana ECC memorija) briše memoriju pri svakom resetu kroz firmver, pa nivo 3 tamo nije vraćao ništa (test S-154). Dva odgovora, oba urađena:

| Način | Šta se dešava | Kad čuva RAD: |
| --- | --- | --- |
| **Topli restart** (podrazumevan na x86_64) | Neo ne traži od BIOS-a da restartuje. Upiše `RAD:` u svoj prozor kao i pre, zaustavi ostale procesore (INIT), DMA uređaja (bus master isključen, osim mostova i grafičke karte), tajmer i sve linije prekida, vrati svoj `.data` kako ga je ostavio boot loader (čistu kopiju pravi `boot.S` pri startu) i uđe u svoju ulaznu tačku kao što to radi GRUB, sa Multiboot2 blokom koji je sam napisao: ista mapa memorije, boot slika, ekran i ACPI koren, i `neo.warm=N` na komandnoj liniji. Firmver se uopšte ne pokreće, pa ne može da obriše memoriju. Svaki drajver ionako resetuje svoj uređaj pri startu (xHCI, HD audio, NVMe, virtio) | uvek, ako skok radi na tom PC-ju |
| **RAD: na DH0:** (nivo 2, prvi deo) | kad je DH0: Neo disk (nije u memoriji), Neo DOS pri završetku (Laku noć, Ponovo pokreni) upiše sve fajlove iz `RAD:` u `DH0:radkeep/` i vrati ih pri sledećem startu ako je `RAD:` došao prazan; kopija se zatim briše | posle pravilnog gašenja ili restarta; **gašenje struje bez gašenja sistema uvek briše RAD:** |

- Log kaže koji put je izabran: `Restart: warm, without the BIOS (kexec): Neo jumps back into itself...`, posle toga `Warm start: Neo jumped back into itself without the BIOS (kexec); memory was kept.` i `Command line: ... neo.warm=1`. Kad skok ne može bezbedno, red je `Restart: no warm jump (<razlog>); through the BIOS instead.`
- Uvek kroz BIOS: tvrdi reset (levi Shift + desni Shift + Esc), Neo DOS `RESTART FULL` (ili `RESTART BIOS`), nova stavka **Ponovo (BIOS)** (Neo meni i padajući meni Neo, ispod Ponovo pokreni), restart posle samoprovere i nova GRUB stavka **restart through the BIOS (if the warm restart freezes)**, koja dodaje `neo.restart=bios`.
- Bez skoka (ide kroz BIOS, sa razlogom): nije prvi procesor, lista PCI zauzeta, lokalni APIC u x2APIC modu dok rade ostali procesori.
- Danas je DH0: Neo disk samo u virtuelnoj mašini (virtio) ili na praznom NVMe disku; na vlasnikovom PC-ju put preko diska čeka USB pisanje (koraci 526 do 531). Fajlovi veći od 256 KiB se još ne pišu na disk (poruka to kaže).
- ARM: restart još ne postoji (gasi se), pa ni topli skok; tamo stavka menija i `RESTART FULL` rade isto što i Ponovo pokreni.
- Probano u QEMU-u: BIOS (PVH) i UEFI (ISO, GRUB, OVMF, GOP 1920x1080), četiri procesora, USB tastatura i tablet, HD audio, dva topla restarta zaredom; RAD:, radni sto i svi uređaji su se vratili. Pravi PC je vlasnikov test (REAL-PC-TEST 4ai).
- Inspirisano: kexec (Linux 2.6.13, 2005); Amigin topli reset koji je čuvao RAD: (AmigaOS 1.3, 1988); Windows 8 „brzo pokretanje” (2012) za kopiju na disku pri gašenju.
- Kod: `fortress/src/arch/x86_64/warm.rs`, `warm_jump` u `boot.S`, `.kexec` u `linker.ld`; `apic::quiet_for_jump`, `apic::init_others`, `pci::stop_dma`; Neo DOS `rad_to_disk`, `rad_from_disk`.

## Novi pravac: snimanje stanja na disk je glavni način, RAD: je eksperiment (12. decembar 2026)

Posle testa S-164 vlasnik je odlučio: *„Tri prsta ostaju, ali su u suštini takođe soft reset OS-a sa snimanjem stanja. Prijatno sam iznenađen koliko je brzo, deluje skoro kao RAD: disk.”* Obe izmene su skoro jednako korisne, sigurnije za izradu i ne menjaju bitno filozofiju rada.

| Šta | Kako | Korak |
| --- | --- | --- |
| **Restart i tri prsta snimaju stanje** | Oba rade isto: prvo **zahtev za snimanje stanja** (`ENV:` u `ENVARC:`, otvoreni programi i dokumenti u `DH0:state/`); tek kad snimanje **javi da je uspelo** dolazi reset OS-a (topli restart, ne ceo PC). Sve se vraća pri sledećem startu. Ako snimanje ne uspe, Neo pita umesto da restartuje. Tri prsta (Ctrl+Alt+Del, Shift+Alt+Alt) se drže oko 2 sekunde, pa nikad ne okidaju slučajno | 697 |
| **Snimak na svakih 5 minuta** | *U slučaju nestanka struje ste 5 minuta nazad gde ste stali.* Dva snimka naizmenično, svaki sa kontrolnim zbirom | 698 |
| **RAD: u memoriji postaje eksperiment** | opcija u **Naprednim podešavanjima**, ne glavni mehanizam; topli restart (616) ostaje kakav je | 699 |
| **Tvrdi reset (pun reset PC-ja kroz BIOS)** | izlaz u nuždi za zamrznut PC, bez snimanja: levi Shift + desni Shift + Esc, i skrivena opcija u **Naprednim podešavanjima** (više nije u Neo meniju) | 697, 699 |

Gašenje struje bez snimanja i dalje gubi ono što nije sačuvano od poslednjeg snimka. Ceo opis u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), grupa 3.

**Urađeno (12. decembar 2026):** tri prsta se drže 2 s, prvo zahtev za snimanje pa reset OS-a, snimak na svakih 5 minuta u dva mesta, `STATE`; testirano u QEMU, pravi PC u [REAL-PC-TEST.sr.md](REAL-PC-TEST.sr.md) 4as.

## Proba

CI proba paljenja koja piše u `RAD:`, restartuje preko Fortress-a i čita sadržaj nazad, u QEMU-u sa BIOS-om i sa UEFI-jem. **Urađeno za BIOS (PVH) paljenja** u `scripts/test-boot-x86_64.sh`: dva fajla u `RAD:`, `RESTART`, oba se vrate; jedan obrisan (u Kantu na RAD:), ponovo `RESTART`, vrate se fajl i Kanta. UEFI dolazi uz probu ISO-a.

## Konceptni hardver (odvojeno)

> `RAD:` koji preživljava nestanak struje (četvrti nivo, sa ultrakondenzatorom ili baterijom i pokretačkim ROM-om) pripada samo konceptnim računarima (konceptni hardver, nije potreban; [CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md)).
