# Broj klikova (korak 1307)

**Lako na vrhu, snaga ispod.** Dvadeset poslova koje ljudi najčešće rade treba da traže **najviše tri klika** na radnom stolu, ili **jedan red** u Neo DOS-u. Ova strana ih nabraja, sa ciljem i redom za Neo DOS. Kolonu za radni sto popunjavamo ručno na pravom računaru (REAL-PC-TEST 4cj, red 20); posao iznad cilja je greška.

Inspirisano: "pravilo tri klika" u veb dizajnu (Jeffrey Zeldman, 2001), Apple Human Interface Guidelines (Macintosh, 1987).

| # | Posao | Cilj na stolu | Neo DOS, jedan red | Sto danas |
| --- | --- | --- | --- | --- |
| 1 | Otvori fajl | 2 (dupli klik) | `OPEN <fajl>` | za brojanje |
| 2 | Nađi fajl ili naredbu | 1 + kucanje (Win+Space) | `NADJI SVE <reč>` | za brojanje |
| 3 | Pošalji sliku | 3 | `SENDTO <fajl>` | za brojanje |
| 4 | Promeni izgled | 2 | `LOOK PICK 1`, `LOOK TRY <ime>` | za brojanje |
| 5 | Slikaj ekran | samo tasteri (Win+Shift+P) | `GRAB` | za brojanje |
| 6 | Poveži Wi-Fi | 3 | `WIFI` | za brojanje |
| 7 | Utakni stik i vidi ga | 1 | `DIR USB0:` | za brojanje |
| 8 | Kopiraj fajl na stik | 2 (prevlačenje) | `COPY <fajl> USB0:` | za brojanje |
| 9 | Obriši fajl, vrati ga | 2 i 2 | `DELETE`, `RESTORE` | za brojanje |
| 10 | Poništi poslednji korak | samo tasteri (Win+U) | `UNDO` | za brojanje |
| 11 | Uvećaj tekst | 2 | `LAKSE 3` | za brojanje |
| 12 | Utišaj sve | 1 (Brzi panel) | `TISINA ON` | za brojanje |
| 13 | Promeni jezik | 1 (gore desno) | `LANG sr` | za brojanje |
| 14 | Vidi skorašnji rad | 2 | `NASTAVI` | za brojanje |
| 15 | Napravi rezervnu kopiju | 2 | `BACKUP DH0:`, `BACKUP STANJE` | za brojanje |
| 16 | Popravi računar | 2 | `POPRAVI` | za brojanje |
| 17 | Odštampaj stranu | 3 | `COPY <fajl> PRT:` | za brojanje |
| 18 | Instaliraj program | 3 | `RIZNICA` | za brojanje |
| 19 | Isključi kameru i snimanje ekrana | 1 (Brzi panel) | `PRIVATNOST ON` | za brojanje |
| 20 | Restart, ili izlaz iz Neo DOS-a | 2 | `RESTART`, `ENDCLI` | za brojanje |

- **Običan korisnik:** svaki posao je prvi red u svom meniju, najviše tri klika daleko.
- **Napredni korisnik:** isti posao kao jedan red Neo DOS-a, u skripti ili na tasteru (MACRO).
- CI provera dubine menija dolazi kasnije (sa Neo Kit prozorima, 617 do 619); do tada se ova lista proverava ručno uz svaki ISO.

## Meni na desni klik, svuda (korak 1412)

Desni taster miša otvara meni koji odgovara mestu klika. Taster Menu i Shift+F10 otvaraju isti meni gde je pokazivač, pa radi i bez miša. Stavke koje ne odgovaraju mestu su posivljene, nikad sakrivene, pa svaki meni zadržava oblik. Svaka stavka pokazuje svoj taster, pa meni uči i tastere.

| Gde klikneš desnim | Šta meni nudi |
| --- | --- |
| Prazan sto ili Traka | Neo DOS, izgled, jezik, O sistemu, Dobrodošli, traka menija uklj./isklj. |
| Gornja traka stola | glavni meni, spušten iznad pokazivača |
| Naslovna traka prozora ili njegovo dugme na Traci | U prvi plan, Na Traku, Pločica ili prozor, Zatvori, Ikona na stolu, Podešavanja ovog programa |
| Pločica Sat | Sat sa kazaljkama, Sat sa ciframa, Tajmer 5 minuta, Štoperica, Kalendar meseca |
| Pločica Merač | Domar, Kazaljke, Brojevi, Struja procesora |
| U Neo DOS-u | Kopiraj red, Nalepi, Opet poslednja, Kratka pomoć, Šta sad? |
| U Quill-u | Ispravi ovu reč (na crvenim tačkicama), Iseci i Kopiraj (sa izborom), Nalepi, Izaberi sve, Podebljano, Link, Znak, Fusnota, Sadržaj, Nađi, Vrati, Pomoć |
| U Gramofonu | Pusti izabranu, Pauza ili Nastavi, Sledeća, Prethodna, Stop, 5 sekundi napred, Tasteri, Priručnik |
| U NeoFilm-u, na klipu | Na traku, Naslov, Vodič, Na vremensku liniju, Vrati, Ponovi, Sačuvaj, Izvezi, Tasteri, Priručnik, Zatvori |
| U NeoFilm-u, na vremenskoj liniji | Seci ovde, Izbaci deo, Pusti / stani, Naslov, Tiša muzika ispod glasa, Vrati, Sačuvaj, Izvezi, U korpu sa snimcima, Tasteri, Priručnik |

- **Krajnji korisnik:** klikni desnim gde jesi; meni ima samo ono što tu ima smisla.
- **Napredni korisnik:** svaka stavka je taster ili Neo DOS naredba, napisana pored nje; programi prave svoj meni sa `neo_gfx::ctxmenu` (jedan izgled za sve).
