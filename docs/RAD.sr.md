# RAD: u osnovnoj verziji

[English](RAD.md) · **Srpski** · Plan, 27. novembar 2026.

`RAD:` je brzi disk u memoriji koji čuva sadržaj preko restarta („Radni sto” u Lako režimu). Vlasnik je odlučio da pripada **osnovnoj Lite verziji**, ne concept artu. Ova strana ga deli na nivoe koje softver može da isporuči na običnom x86_64 PC-ju ili ARM ploči.

| Nivo | Šta | Traži | Stanje |
| --- | --- | --- | --- |
| 1 | `RAM:` i `RAD:` kao volumeni u memoriji u Neo DOS-u i Ormaru; svaki blok ima kontrolni zbir, oštećen volumen se ne montira i poruka objašnjava zašto | servis za blokove u memoriji, servis fajl sistema | **urađeno** (30.11.2026: u memoriji kernela, CRC-32 po fajlu, zasad do 64 MiB svaki; `AVAIL RAM:`/`RAD:`, `MEM`) |
| 2 | „Sačuvaj RAD: pri gašenju”: sadržaj se upisuje na disk (sažeto) i vraća pri sledećem paljenju | drajver za upis na disk (NVMe ili AHCI), koji još ne postoji | blokirano |
| 3 | **Preživljava restart koji Neo sam pokrene** (restart posle ažuriranja, „Restartuj” u meniju): Fortress čuva rezervisan region, vraća se na svoju ulaznu tačku bez resetovanja memorije od strane firmvera, nalazi region po zaglavlju i proverava ga | rezervisan region iz mape memorije, put restarta koji ponovo inicijalizuje uređaje (xHCI i druge), proba u QEMU-u | za uraditi |

**Šta običan PC ne može da obeća:** hardverski reset ili isključenje struje može da obriše memoriju, a ne mora; odlučuje firmver. Zato se nivo 3 obećava samo za restarte koje Neo sam izvodi. Za sve ostalo važi nivo 2, ili iskrena poruka.

## Podešavanja

- Veličina: deo memorije, podesiv. Predlog je jedna osmina RAM-a podrazumevano (4 GB na PC-ju sa 32 GB, 1 GB na Raspberry Pi 5 sa 8 GB); memoriju troše samo fajlovi koje drži.
- Dinamički (vlasnik, 30.11.2026): i `RAM:` i `RAD:` rastu i smanjuju se sa fajlovima i uzimaju se iz slobodnog RAM-a; granica je podešavanje u ENV: (`SETENV SAVE rad-max 1/8`). Merač i `MEM` to pokazuju kao zauzeto, kao stariji Windows keš, ali ubrzava rad. Za nivo 3 rezerviše se samo zauzeti deo i mala rezerva.
- Uloge (vlasnik, 30.11.2026): `RAM:` je korisnikov radni disk (nestaje na restartu); `RAD:` je zaštićen za sistem, dokumente i ENVARC:. Korisnik može privremeno da kopira fajl u `RAD:` i da ga vrati.
- Oznake Brave važe. Bez hardverskog skladišta ključeva, fajlovi sa oznakom Lično ne drže u `RAD:` osim ako je šifrovan lozinkom.
- Podizanje sistema sa njega, kao na Amigi, za brze probe slika.

## Proba

CI proba paljenja koja piše u `RAD:`, restartuje preko Fortress-a i čita sadržaj nazad, u QEMU-u sa BIOS-om i sa UEFI-jem.

## Konceptni hardver (odvojeno)

> `RAD:` koji preživljava nestanak struje (četvrti nivo, sa ultrakondenzatorom ili baterijom i pokretačkim ROM-om) pripada samo konceptnim računarima (konceptni hardver, nije potreban; [CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md)).
