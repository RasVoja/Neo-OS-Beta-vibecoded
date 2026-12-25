# Zadaci za test: priručnik

[English](TESTER.md)

Prozor zadataka za test pokazuje svaki zadatak test liste kao listu obaveza: kućica za svaki zadatak, ispod ceo tekst i tvoj komentar. Koristi iste oznake i komentare kao Neo DOS naredbe, a brojevi su isti kao u Word fajlu preostalih zadataka. Lako na vrhu: klikni kućicu, pritisni P, F ili S. Moć ispod: `TESTER PASS|FAIL|SKIP <n>`, `TESTER NOTE <n> <tekst>` i `TESTER KRENI` i dalje rade, a oznake su u običnim fajlovima.

Kratka pomoć je F1 u prozoru.

## Vodič za korisnika

| Zadatak | Kako |
| --- | --- |
| Otvori listu | Traka menija › Pomoć › Testiranje › *Zadaci za test (lista)*, ili `TESTER PROZOR` (EN `TESTER WINDOW`) |
| Kretanje | Strelice gore i dole, Page Up i Page Down, točkić; klik bira zadatak |
| Označi zadatak | P prošao, F pao, S preskočen (dolazi sledeći); klik na kućicu ide otvoren › prošao › pao › preskočen › otvoren; Space ga opet otvara |
| Napiši komentar | C ili Enter; kucaj, Enter čuva, Esc odustaje. `*` na kraju reda znači da zadatak ima komentar |
| Samo ono što je ostalo | O (ili *Otvoreni*): samo otvoreni zadaci; O opet pokazuje sve |
| Izvezi rezultate | E (ili *Izvezi*): tester-results.txt i tester-results.md na stiku, ili na DH0: bez njega |
| Prijavi grešku | R (ili *Prijavi grešku*): u jednom redu reci šta se desilo, Enter; neo-bug-report.md sa buildom, oznakama, komentarima i krajem dnevnika pokretanja ide na stik ili DH0: |
| Zatvori | Esc; oznake i komentari su već sačuvani |

## Referenca

| Naredba, taster ili fajl | Šta radi |
| --- | --- |
| `TESTER PROZOR` / `TESTER WINDOW` | lista kao prozor |
| `TESTER` | testerski sto: build, broj zadataka, GitHub adresa |
| `TESTER TASKS [n|ALL]` | lista u Neo DOS-u, po 20 |
| `TESTER PASS|FAIL|SKIP <n> [komentar]` | označava zadatak iz Neo DOS-a |
| `TESTER NOTE <n> <tekst>` | komentar |
| `TESTER KRENI [n]` / `TESTER GO` | zadatak po zadatak u Neo DOS-u |
| `TESTER EXPORT`, `TESTER REPORT <tekst>` | rezultati; prijava greške |
| `DH0:tester/marks`, `DH0:tester/notes` | oznake i komentari (na stiku kad Neo radi sa njega) |
| `BOOT:tools/tester/tasks-sr.z`, `tasks-en.z` | lista ugrađena u ovaj ISO, ista kao Word fajl |

## Lekcija: jedan test za minut

1. Pomoć › Testiranje › Zadaci za test (lista). Izabran je prvi otvoreni zadatak.
2. Pročitaj *Probaj* i *Očekuj* ispod liste, uradi to.
3. Pritisni P ako radi, F ako ne; za F pritisni C i reci šta si video.
4. Kad završiš za danas, pritisni E i odnesi stik do PC-ja; pošalji tester-results.txt.
