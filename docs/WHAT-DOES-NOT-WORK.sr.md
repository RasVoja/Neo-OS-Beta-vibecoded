# Šta ne radi (još, ili nikad)

[English](WHAT-DOES-NOT-WORK.md) · **Srpski** · Ažurirano 31. decembra 2026, test ISO S-189 (build ca79391)

Vlasnik (31. decembar 2026): *„Odmah navesti ono što je poznato da ne radi, istaći to i u promo, docs i u zasebnom fajlu.“* Ovo je taj fajl. Kaže se prvo, pre bilo kog spiska mogućnosti, da niko ne instalira Neo očekujući ono što ne radi. U sistemu će isti spisak biti Pomoć › **Šta ne radi** i Neo DOS `NERADI` / `KNOWN` (koraci 1761 do 1767 u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md)). Slobodni putevi koji smanjuju svako ograničenje: [FAIR-LIMITS.sr.md](FAIR-LIMITS.sr.md).

Četiri vrste, kao u sistemu:

| Vrsta | Značenje |
| --- | --- |
| **Nikad** | Ne može da radi u Neu, a razlog nije u našim rukama (proizvođač blokira, zatvorena licenca, nema slobodnog drajvera). Ove stavke dodaje i briše samo vlasnik. |
| **Čeka upstream** | Treba rad u slobodnom projektu na kom Neo stoji (Linux, Mesa, WebKit, Wine i drugi). |
| **Radimo na tome** | U roadmapu je; prioritet kaže koliko brzo. |
| **Popravljeno u S-xxx** | Popravljeno; ostaje ovde jedno izdanje da testeri provere. |

## Danas: šta je poznato da ne radi (31. decembar 2026)

Neo je na oko 6,5 % procene za 1.0. Ovo su rupe na koje tester danas naiđe.

| Šta | Vrsta | Prioritet | Šta umesto toga | Korak |
| --- | --- | --- | --- | --- |
| **ARM (Raspberry Pi 5 i drugi) nije testiran** na pravom hardveru; u QEMU-u je otvoren povremen pad pri startu | Radimo na tome (čeka ARM testera) | HIGH kad tester javi | Koristi x86_64 PC; ARM testeri, javite | ARM pravilo |
| **Još nema Linux kutije**: nema Flatpak programa, pa ni GIMP-a, Inkscape-a, Kdenlive-a, Firefox-a, Steam-a ni Linux igara | Radimo na tome | TOP (blokira mnogo koraka) | Koristi Neo programe (Pero, NeoFilm, Gramofon, Kalendar, Tabela) | 632, 723-727 |
| **Još nema veb pregledača** (Putnik je planiran, nije kodiran) | Radimo na tome | TOP posle Linux kutije | Za veb za sada koristi drugi sistem | 894, 700-703 |
| **Nema Wine-a za Windows programe** | Radimo na tome | posle Linux kutije | još ništa | 1769 |
| **Ugrađen zvuk na pločama koje kodek drže na USB-u** (na primer ASRock WRX80 Creator, Realtek ALC1220 preko USB-a) daje „no codec“ | Radimo na tome | HIGH | Na takvim pločama još ništa; korak 689 donosi USB zvuk | 689 |
| **Radni sto na Intel Arc B580 radi na jednostavnom ekranu** (još nema izvornog prikaza; prvi deo 1260 čeka vlasnikov test) | Radimo na tome | TOP | Radi na 1920 x 1080 u osnovnom režimu | 1260 |
| **Bluetooth i Wi-Fi su samo prvi delovi**, probani u QEMU-u, još ne na pravom PC-ju | Radimo na tome | HIGH | Koristi LAN kabl (Intel, Realtek, Marvell prvi deo) | 625-628 |
| **Testiran samo na jednom pravom PC-ju** (Threadripper PRO 3945WX, Arc B580); drugi PC-jevi nisu provereni | Radimo na tome | HIGH | Prijavi svoj PC kroz Testerski sto | 691, 1780 |
| **Pero još ne čita RTF** (DOCX i ODT rade) | Radimo na tome | običan | Na drugom računaru snimi kao DOCX ili ODT | 766 |
| **RAD: u memoriji ne preživi restart na WRX80** (ECC briše RAM) | Nikad na toj ploči (hardver) | nema | RAD: se umesto toga snima na disk pri gašenju | 616 |
| **Dual boot sa Windows-om** proveren je samo na vlasnikovom PC-ju, ne na mnogo instalacija Windows 10 i 11 | Radimo na tome | HIGH | **Zapiši BitLocker ključ pre testa** | 673 |

## Nikad: šta ne može da radi u Neu, i zašto

| Šta | Zašto | Šta Neo nudi umesto toga |
| --- | --- | --- |
| Mrežne igre čiji anti-cheat radi u Windows kernelu i čiji proizvođač ne dozvoljava Linux | Odlučuje proizvođač igre; nijedan slobodan projekat to ne može da promeni | Windows na drugom disku, pokrenut iz Neo boot menija (673, 1776) |
| Zaštićen strim video (Widevine) **isporučen na ISO-u** | Zatvorena licenca; nijedan slobodan sistem ne sme da ga isporuči | Putnik pita jednom i preuzme ga samo ako kažeš da (1782, 1.1) |
| Windows drajveri za hardver | Neo nije Windows; koristi Neo i Linux drajvere | Neo spisak hardvera pre kupovine (1780) |
| Windows programi kojima treba sopstveni drajver u kernelu (neke zaštite od kopiranja, neki VPN-ovi i sistemski alati) | Wine pokreće programe, ne Windows drajvere kernela | Strana *Umesto* (1195, 1771) |
| macOS i iOS programi | Zatvoreni sistemi bez slobodnog načina da se pokrenu | Strana *Umesto*, uvoz iz Kofera (1560-1578) |
| AI iz oblaka bilo koje kompanije u Neu | Pravilo vlasnika: nema AI iz oblaka kompanije u proizvodu | Neo asistent, offline (1.2) |

## Čeka upstream

| Šta | Projekat | Šta Neo radi u međuvremenu |
| --- | --- | --- |
| Najnovije grafičke kartice, Wi-Fi i Bluetooth čipovi na dan kad izađu u prodaju | Linux kernel, Mesa, linux-firmware | Osnovni režim uz mirnu poruku (1779); kanal drajvera *Najnovije* u 1.1 (1777) |
| Sajtovi napravljeni samo za Chrome | WebKit | Drugi motor po kartici, Firefox iz Linux kutije (251, 1781); pokvareni sajtovi se prijavljuju upstream-u (1783) |
| Windows igre i programi koje Wine i Proton još ne pokreću | Wine, Proton | Oznake na polici i u Riznici (1768, 1773) |

## Kako prijaviti i kako se određuje prioritet

- **Sada**: otvori Issue na GitHub-u ili koristi listu Testerskog stola u [REAL-PC-TEST.sr.md](REAL-PC-TEST.sr.md); `BUGREPORT` (813) već pravi prijavu bez privatnih podataka.
- **Kasnije u 1.0**: *Ovo ne radi* u meniju Pomoć svakog programa, na desnom kliku svake ikone, i nacrt koji sistem sam napiše posle pada ili zastoja. Ništa ne ide bez tvog „da“ (1763, 1764).
- **Prioritet** (1765): broj prijava × težina (gubi podatke 5, ne pokreće se 4, pogrešan rezultat 3, sporo 2, ružno izgleda 1), plus vlasnikov TOP ili HIGH. Greške koje mogu odmah da se poprave popravljaju se u istom PR-u (pravilo BUGFIX).

## U promou

Svaka promo strana, brošura i video koji nabrajaju šta Neo radi nose kratak tekst *Fer ograničenja* ([FAIR-LIMITS.sr.md](FAIR-LIMITS.sr.md)) i vezu na ovu stranu. Nijedna stavka *Nikad* se ne pokazuje kao funkcija, i ništa iz *Radimo na tome* se ne pokazuje bez „planirano za 1.0“ (ili 1.1, 1.2).

Vidi i: [FAIR-LIMITS.sr.md](FAIR-LIMITS.sr.md), [STATUS.sr.md](STATUS.sr.md), [COMPARISON.sr.md](COMPARISON.sr.md).
