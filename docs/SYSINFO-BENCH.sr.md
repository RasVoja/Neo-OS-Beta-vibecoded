# Neo SysInfo: BENCH odrasta

[English](SYSINFO-BENCH.md) · **Srpski** · Plan, 30. novembar 2026 · **NIZAK prioritet** (posle ISO testa i QL/ICE Look-a)

*Stranica plana; koraci 419 do 421 su kodirani (4. decembar 2026), 422 do 424 dolaze ([lite]).*

Danas `BENCH` u Neo DOS-u pušta deset mešanih memorijskih testova i daje jedan "Neo memory score" (PR #138). Vlasnik želi da postane ono što je SysInfo bio na Amigi: brojevi koji se **porede**, reči koje **nasmeju** i **lep prozor**.

Inspirisano: SysInfo, Nic Wilson (Amiga, 1990-e; Dhrystones, MIPS, trake prema A600/A1200/A3000/A4000), AIBB (Amiga, 1990-e), sysbench (Linux, 2004), Geekbench browser (2007).

## Šta će raditi

| Deo | Šta | Zašto |
| --- | --- | --- |
| Referentne mašine | Svaki rezultat se poredi sa nekoliko stalnih referenci: QEMU (CI mašina), Raspberry Pi 5, AMD Zen 2 PC (vlasnikov Threadripper 3945WX), Intel laptop 10. generacije | "2,4x od Pi 5" kaže više od "4123 MB/s" |
| Opisno i numerički | Svaki test: broj, relativna brzina (referenca = 1,0) i reč ("puž", "žustar", "raketa"); na kraju jedna **srednja ocena** (geometrijska sredina relativnih brzina) | Čitljivo detetu, tačno profesionalcu |
| Šaljivi opisi | Red po opsegu rezultata, kao u SysInfu, na SR i EN; srpski/jugo dodir (npr. "brže od Fiće nizbrdo", "kao Galaksija na steroidima") | Zabava je deo lajtmotiva |
| Lep prozor | Prozor *Neo SysInfo*: procesor, memorija, volumeni i horizontalni grafikoni prema referencama (ovaj PC istaknut), u trenutnom izgledu (ICE, Workbench, …) | Izgled Amiga SysInfa koji vlasnik pamti |
| Anonimna razmena | `BENCH SAVE` piše mali tekst fajl (bez imena, serijskih brojeva, IP-a): model procesora, jezgra/niti, RAM, build OS-a, rezultati. Ljudi ga slobodno šalju; javna lista u repou raste od njih | Uporedivi podaci bez gubitka privatnosti |
| Standardni deo | Kasnije: stalni podskup na način sysbench-a (CPU prosti brojevi, memorija, niti, fajl I/O), da se brojevi slažu sa onim što Linux korisnici znaju | Kredibilitet i van našeg sveta |

## Koraci i procena

| Korak | Šta | Procena |
| --- | --- | --- |
| 419 | CPU testovi pored memorije: celobrojna petlja na način Dhrystone-a, test pokretnog zareza, višejezgarno merenje na svim procesorima (SMP poslovi) | 0,4 čovek-meseca |
| 420 | Tabela referenci u OS-u (QEMU, Pi 5, Zen 2, Intel 10. gen), relativna brzina po testu, srednja ocena (geometrijska sredina), opsezi sa šaljivim SR/EN redovima | 0,3 čovek-meseca |
| 421 | `BENCH SAVE`: anoniman fajl rezultata na RAM:/DH0:; opisan format; folder `bench-results/` u javnom repou sa uputstvom | 0,2 čovek-meseca |
| 422 | Prozor *Neo SysInfo*: podaci o sistemu i grafikoni prema referencama, prati trenutni izgled | 0,6 čovek-meseci |
| 423 | Standardni deo na način sysbench-a (CPU prosti brojevi, memorija, niti, fajl I/O na RAM:/RAD:) | 0,5 čovek-meseci |
| 424 | Dokumentacija SR+EN, stranica u Pomoći, demo HTML stranica; video tek na milestone-u | 0,2 čovek-meseca |

Ukupno oko **2,2 čovek-meseca**. Sledeći slobodan korak posle ovoga: 425.

## Kodirano (4. decembar 2026): koraci 419, 420 i 421

| Korak | Urađeno sada |
| --- | --- |
| 419 | `BENCH` posle deset memorijskih testova pušta tri testa procesora: petlju sa celim brojevima na način Dhrystone-a i float test na jednom procesoru, i isti posao sa celim brojevima na svim procesorima odjednom kao poslove jezgra (hardverski poziv 13, `cores=N one=X all=Y`). Float je softverski do FPU profila (koraci 496 do 503), i red to kaže |
| 420 | Tabela poređenja u Neo DOS-u: QEMU (izmeren na CI mašini), Raspberry Pi 5, AMD Zen 2 (TR 3945WX), Intel laptop 10. generacije (**procene** dok testeri ne pošalju rezultate). Svaki red pokazuje broj, brzinu prema Pi 5 (1.0x) i reč (puž, kornjača, žustar, brz, raketa); na kraju **Neo ocena**, geometrijska sredina svih 13 testova prema svakoj mašini, i red presude na SR ili EN (*Brže od Fiće nizbrdo*, *Kao Galaksija na steroidima*) |
| 421 | `BENCH SAVE` upisuje `bench-result.txt` na DH0: (RAM: kad DH0: ne može da se piše): verzija, model procesora, jezgra, niti, memorija, 13 rezultata, ocena; bez imena, serijskih brojeva i adresa. Javni repo dobija `bench-results/` sa uputstvom na SR i EN i prvim fajlom (QEMU, 4 procesora) |

Sledeće: 422 prozor *Neo SysInfo*, 423 deo na način sysbench-a, 424 stranica u Pomoći i demo.

## Kodirano (4. decembar 2026): korak 422

| Deo | Urađeno sada |
| --- | --- |
| Prozor | *Neo SysInfo* se otvara sam kad `BENCH` završi (Dijana: „BENCH je gotov: Neo SysInfo."); to je strana prozora Dobrodošli, pa prati trenutni izgled (Srebrni, ICE, Sivi ured, Srbija) |
| Podaci | Model procesora i red o mašini (jezgra, niti, RAM) iz sistema |
| Trake | *Ovaj PC* u boji naglaska, pa QEMU (CI), Raspberry Pi 5, AMD Zen 2 i Intel 10. gen, sve u jedinicama Pi 5 (Pi 5 = 1.0x), svaka sa brojem |
| Meni | Neo › *Neo SysInfo* u traci menija gore pokazuje poslednje rezultate; pre prvog BENCH-a ukuca `BENCH` u Neo DOS, i prozor se otvori kad završi |
| Jezik | Natpisi na jednom jeziku (SR ili EN), i u dvojezičnom režimu |

Memorija i diskovi u prozoru, i doterivanje po temi, dolaze sa 424. Sledeće: 423 deo na način sysbench-a.

## Kodirano (4. decembar 2026): korak 423

`BENCH STANDARD` (i `BENCH STD`, `BENCH SYSBENCH`) pušta posao sysbench-a 1.0, pa se broj poklapa sa onim što mere korisnici Linuxa. Svaki red se završava Linux komandom za poređenje.

| Test | Šta Neo radi | Linux komanda |
| --- | --- | --- |
| cpu, 1 nit | događaja u sekundi; događaj proverava da li je prost svaki broj od 3 do 10000, kao sysbench (u jezgru, hardverski poziv 14) | `sysbench cpu run` |
| cpu, N niti | isto na svim procesorima odjednom (vidi se kad ih ima više od jednog) | `sysbench cpu --threads=N run` |
| memorija pisanje / čitanje | isti blok od 1 KiB piše se ili čita ukrug (pa je to, kao u sysbench-u, najbliži keš), MiB/s | `sysbench memory run`, `--memory-oper=read` |
| threads | put Neo raspoređivača: poruke poslate i primljene kroz port, događaja u sekundi | `sysbench threads run` (nije isti posao; najbliže što Neo ima) |
| fileio seqwr / seqrd | fajl od 128 KiB upisan na RAM: i pročitan u blokovima od 16 KiB, MiB/s | `sysbench fileio --file-test-mode=seqwr run` (i `seqrd`) |

Isto kao lista: cpu na jednom i na svim procesorima, pisanje i čitanje memorije, threads kao poruke kroz port, fileio na RAM:. Merenja traju četvrt sekunde, ne deset sekundi kao u sysbench-u, pa je nekoliko procenata gore-dole šum. Na ARM-u cpu redovi dolaze kasnije (prvo x86_64).

Sledeće: 424 stranica u Pomoći i demo.

## Kodirano (4. decembar 2026): korak 424, stavka reda 7 gotova

| Deo | Urađeno sada |
| --- | --- |
| Prozor Pomoć | Pomoć › Pomoć ima deveti red, **BENCH  Brzina, SysInfo**: klik pušta BENCH, a Neo SysInfo se otvori kad završi |
| Neo DOS | `HELP` navodi `BENCH`, `BENCH SAVE` i `BENCH STANDARD` na SR i EN |
| Demo | [neo-sysinfo.html](html/sr/demo/neo-sysinfo.html) (EN: [neo-sysinfo.html](html/en/demo/neo-sysinfo.html)): izaberi mašinu ili brzinu, pusti BENCH ili BENCH STANDARD, vidi redove Neo DOS-a i trake SysInfo-a; na strani sa demoima |
| Dokumentacija | Ova strana, PROGRESS i REAL-PC-TEST 4aa do 4ac, na SR i EN |

Isto kao lista: red u Pomoći, pomoć u Neo DOS-u, demo u pregledaču, dokumentacija. Video tek na milestone-u (pravilo renderovanja). Za kasnije ostaje: memorija i diskovi u prozoru, i pravi brojevi za Pi 5, Zen 2 i Intel kad testeri pošalju `BENCH SAVE` fajlove.
