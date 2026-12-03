# Neo SysInfo: BENCH odrasta

[English](SYSINFO-BENCH.md) · **Srpski** · Plan, 30. novembar 2026 · **NIZAK prioritet** (posle ISO testa i QL/ICE Look-a)

*Stranica plana; kodiran je samo prvi deo. Koraci 419 do 424 ([lite]).*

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
