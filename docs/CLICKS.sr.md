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
