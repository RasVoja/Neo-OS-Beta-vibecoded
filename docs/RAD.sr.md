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
- **Još ne:** ARM (tamo još nema restarta), skok nazad na ulaz kernela bez firmvera (koristi se topli reset PC-ja; da li firmver čuva RAM pri toplom resetu pita [REAL-PC-TEST.sr.md](REAL-PC-TEST.sr.md) 4q), privatni fajlovi, podizanje slike kernela sa `RAD:` (za brze probe slika).
- **`ENVARC:` na `RAD:`:** na PC-ju bez Neo diska DH0: je u memoriji; tada se svaki `SETENV SAVE` čuva i u `RAD:envarc/` (a `UNSETENV SAVE` ga i odatle briše). Pri pokretanju Neo DOS ih vraća u `DH0:envarc/` pre nego što se ENV: učita (`ENVARC: 2 settings came back from RAD: (kept over the restart)`), a boot ekran iz njih uzima izgled. Tako izgled, tura i ostala podešavanja traju posle restarta (ne posle gašenja) na ISO-u.
- **Podizanje sa `RAD:`:** ako `RAD:` ima `s/startup-sequence`, Neo DOS ga pokreće na startu, posle onog sa DH0: (`Running RAD:s/startup-sequence`), kao Amiga podignuta sa RAD:.
- Kod: `fortress/src/radkeep.rs`; alokator okvira `claim` i `release`; `SpinLock::try_lock`; Neo DOS `envarc_on_rad`, `envarc_from_rad`.

## Proba

CI proba paljenja koja piše u `RAD:`, restartuje preko Fortress-a i čita sadržaj nazad, u QEMU-u sa BIOS-om i sa UEFI-jem. **Urađeno za BIOS (PVH) paljenja** u `scripts/test-boot-x86_64.sh`: dva fajla u `RAD:`, `RESTART`, oba se vrate; jedan obrisan (u Kantu na RAD:), ponovo `RESTART`, vrate se fajl i Kanta. UEFI dolazi uz probu ISO-a.

## Konceptni hardver (odvojeno)

> `RAD:` koji preživljava nestanak struje (četvrti nivo, sa ultrakondenzatorom ili baterijom i pokretačkim ROM-om) pripada samo konceptnim računarima (konceptni hardver, nije potreban; [CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md)).
