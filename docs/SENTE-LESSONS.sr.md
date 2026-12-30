# Sente: šta Neo može da nauči od nativnih programa za Haiku

[English](SENTE-LESSONS.md) · **Srpski** · Istraživanje i koraci, 24. decembar 2026 · samo dokumentacija, ništa nije kodirano

Vlasnik je pitao (24. decembar 2026): *„Šta možemo da naučimo od Sente proširenja za Haiku?”* ([getsente.io](https://getsente.io/)) i poslao spisak programa iz autorove objave na r/haiku. Sente je mali lični projekat, *„nativni programi za Haiku, napravljeni da pripadaju jedni drugima”*, napravljen u Londonu, za Haiku R1/beta 6 i novije i za air/OS na ARM64. Izvori: sajt Sente i autorova objava. Sajt **ne navodi licencu**; kod je na GitHub-u pod `sente-os`, i licenca svakog repozitorijuma mora da se proveri pre nego što iko uopšte pročita kod. **Neo ne kopira Sente kod**: učimo samo ideje.

Pravila koja važe i ovde: funkcije rastu u programima koje Neo već ima, nikad kao nove aplikacije; x86_64 prvi; bez naloga i bez oblaka kompanije; svaka ideja ima *Inspirisano*, srpski ugao i red za krajnjeg i za naprednog korisnika.

## Četiri pravila Sente

| Pravilo | U Sente | U Neo-u |
| --- | --- | --- |
| Dosledno | programi dele pravila i jedan izgled | `neo-ui.library`, provera jednog izgleda (1204) |
| Nativno | programi prate kako je Haiku zamišljen | Neo Kit, biblioteke u Amiga stilu, bez izgleda tuđeg toolkita |
| Povezano | programi rade zajedno i čine ceo sto boljim | **novo: korak 1344**, provera *Povezano* po programu |
| Usredsređeno | svaki program dobro radi jednu stvar | pravilo *prvo proširi program, pa tek onda dodaj novi* |

## Sente programi i šta Neo već ima

| Sente program | Šta je | Neo danas | Nov korak |
| --- | --- | --- | --- |
| Bento | centar za softver, menja HaikuDepot; `pkgman add-repo` | Riznica (878 do 884) | **1350** više izvora, više programa odjednom |
| Games | pokretač besplatnih, klasičnih PC (tvoje kopije) i konzolnih igara | Arkadna sala (292 do 297) | **1351** jedna biblioteka igara, polica *Domaće igre* |
| Flit | nativni pregledač na Ladybird-u | Putnik (894) na WebKit-u, Gecko-u, Chromium-u | **1352** Ladybird kao motor za proveru (1.2) |
| Ditty | plejer u stilu Winamp-a 2, skinovi, MilkDrop, internet radio, mini plejer u Deskbar-u | skinovi Gramofona (312, 328, 441), radio (315) | **1346** prvo srpski radio, **1347** mini plejer na Traci |
| Kino | lak video plejer | Bioskop (1241) | nema |
| Maps | prikaz OpenStreetMap-a | Mapa (210 do 214) | kroz **1349** (omiljena mesta u Win+Space) |
| Telly | IPTV, oko 2.000 besplatnih kanala iz 80+ zemalja, sopstvene liste, bez registracije | ništa | **1345** besplatna TV u Bioskopu, Srbija prva |
| Cally | mini kalendar u Deskbar-u | Kalendar, porodični kalendar (907) | **1348** mini kalendar sa sata |
| Boffin | asistent koji radi prvo bez interneta | Pitaj Neo (668 do 672) | kroz **1349** (red *Pitaj Neo*) |
| Spotty | Spotlight/Alfred na Alt+Space: programi, dokumenti, igre, omiljena mesta, obeleživači | Win+Space (921, 1213, 1228, 1305) | **1349** nalazi više, Alt+Space kao opcija |
| Markdown | prikaz i uređivanje Markdown-a | režimi Pera (194 do 197) | nema |

## Srpski ugao

- **TV (1345):** Srbija i region prvi; samo strimovi koje emiter sam nudi besplatno; iskrena poruka *Ovaj kanal trenutno nije dostupan*.
- **Radio (1346):** Radio Beograd 1, 2, 3 i 202 i lokalne stanice na prvom startu.
- **Kalendar (1348):** pravoslavni praznici, slava i imendani sa sata.
- **Igre (1351):** polica *Domaće igre* za jugoslovenske i srpske igre čiji autori to dozvoljavaju.

## Koraci

Koraci su 1344 do 1352 u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), odeljak *Pouke iz Sente*. 1.0: 4 č-m, 1.1: 8,5 č-m, 1.2: 0,5 č-m. Sledeći slobodan korak: 1353.
