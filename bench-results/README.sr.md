# BENCH rezultati

[English](README.md) · **Srpski**

Rezultati koje ljudi šalju sa svojih računara, da bi Neo-ova tabela
poređenja (QEMU, Raspberry Pi 5, AMD Zen 2, Intel 10. generacije) imala
izmerene brojeve umesto procena (docs/SYSINFO-BENCH.sr.md, koraci 419 do
421).

## Kako se pravi

1. Pokreni Neo (USB ili ISO) na računaru.
2. U Neo DOS-u otkucaj `BENCH SAVE`. Pušta sve testove (oko 5 sekundi) i
   upisuje `bench-result.txt` na DH0: (ili RAM: kad DH0: ne može da se piše).
3. `TYPE DH0:bench-result.txt` ga pokazuje; prekopiraj ga sa USB-a ili
   slikaj ekran.
4. Dodaj ga ovde pull request-om nazvanim po računaru, na primer
   `ryzen-5-3600-16gb.txt`, ili ga pošalji projektu kako god ti odgovara.

## Šta je u njemu

Samo ono što poredi računare: verzija sistema, model procesora, jezgra,
niti, količina memorije, 13 rezultata i ocena. Bez imena, serijskih
brojeva, mrežnih i disk adresa. Format (verzija 1):

| Red | Značenje |
| --- | --- |
| `os=`, `cpu=`, `machine=`, `processors=` | verzija, procesor, jezgra, niti i memorija, korišćeni procesori |
| `copy4k=` ... `back=` | deset memorijskih testova, MB/s |
| `int=`, `float=`, `all=` | celi brojevi i float na jednom procesoru, celi brojevi na svima, miliona operacija u sekundi |
| `mark_pi5_milli=` | geometrijska sredina prema Raspberry Pi 5, puta 1000 |

`qemu-ci-4cpu.txt` je prvi: QEMU sa 4 procesora, mašina na kojoj radi CI.
