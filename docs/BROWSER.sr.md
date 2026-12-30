# Pregledač: pregled za 1.0, 1.1 i 1.2

Pregledač je program koji se najčešće otvara, pa dobija jednu stranu koja ga pokazuje celog: šta dolazi u 1.0, šta dodaje 1.1, a šta 1.2. Vlasnik je tražio ovaj pregled u README-u, promo materijalu, dokumentaciji i videu (12. decembar 2026). Ova strana **ne dodaje korake u plan**: skuplja korake koji već postoje. **Prvi pregledač je u 1.0** (vlasnik, 17. decembar 2026: *„Bez browsera OS danas nema smisla”*): korak 894 u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) je sam pregledač; ozbiljniji apdejti i retro modovi (Retro prikaz 877, 704 do 707) ostaju za 1.1 i 1.2. Detalji svake opcije, sa *Inspirisano sa*, stavkom menija i srpskim aspektom, su u [BROWSER-OPTIONS.sr.md](BROWSER-OPTIONS.sr.md) (koraci 700 do 707).

**Ime (odlučeno 17. decembra 2026):** **Putnik** na srpskom, **Voyager** na engleskom (odeljak 6). Ispod, *Pregledač* znači Putnik.

**Parole:** *Kraj ratova pregledača* (*End of Web Wars*) · **Mirno pregledanje, tvoja pravila.** (engleski: *Calm browsing, your rules*). Bez superlativa koji Neo porede sa drugim pregledačem po imenu.

## 1. Pravilo u jednoj tabeli

| Načelo | Šta znači |
|---|---|
| Jedan Pregledač | Nema drugog programa za veb: motori, privatnost i paneli rastu u jednom Pregledaču ([MORE-IN-EACH.sr.md](MORE-IN-EACH.sr.md)) |
| Motor za stranicu, ne stranica za motor | Pregledač bira motor po kartici i po sajtu; ti vidiš samo stranicu |
| Privatnost uključena od prvog dana | Bez naloga, bez oblaka kompanije, zaštita uključena čim ga prvi put otvoriš |
| Pretraga bez AI | Mojeek podrazumevano, DuckDuckGo NoAI kao brzi izbor, sopstveni SearXNG kao dodatni izbor; nikad Google kao podrazumevani |
| Bez AI kompanija | Nema Opera Aria ni Brave Leo; jedini asistent je Pitaj Neo (1.2, offline, otvoreni model) |
| Prvo x86_64 | Svaka opcija prvo na x86_64, ARM stub dok ARM tester ne javi |

## 2. Po verzijama

| Verzija | Motori i pretraga | Privatnost i bezbednost | Udobnost | Koraci | č-m (procena) |
|---|---|---|---|---|---|
| **1.0** | **Osnova Putnika (894, prvi pregledač u 1.0):** WebKit veb prikaz u Neo prozoru, adresna traka sa pretragom, kartice, istorija, obeleživači, preuzimanja, katanac; drugi motor (Servo ili Gecko) po kartici kad stranica ne radi; zajednički obeleživači, Ključar, pravila Brave | Štit po sajtu, kolačić-baneri se odbijaju sami, čisti linkovi, samo HTTPS, Zaboravi ovaj sajt | Kartice sa strane, gomile kartica, dve stranice jedna pored druge, radni prostori = Neo Projekti, Brzo biranje, Win+K brze komande, pokreti mišem, teme prate Neo izgled, uspavane kartice i ograničenja, Čitač sa čitanjem naglas, stranica ćirilicom ili latinicom | 894, 251, 700-703, 876 | 5 za 894, ~7 za 700-703 (251 je u 251-257) |
| **1.1** | isto | Zaštita od otiska pregledača, privatni prozor kroz Tor, kontejneri vezani za korisničke profile, sinhronizacija samo između tvojih Neo računara, WireGuard VPN u podešavanjima mreže (podrazumevano isključen), odbrana na vratima: iskačući prozori, lažna obaveštenja, liste za phishing, Karantin za preuzimanja sa ClamAV-om, sandbox po kartici | Lanci komandi, bočni panel sa Neo programima, Zaviri u link, video iskače u svoj prozor, snimak cele stranice u Isečke | 704-707 | ~9,4 |
| **1.2** | **Tri motora ovim redom:** prvi WebKit (najbrži), drugi Gecko, treći Chromium kao poslednja rezerva, prvi samo gde se pokaže da najbolje prikazuje | *Sakrij AI kutije na stranicama* (čet-oblačići i AI odgovori koje sajtovi guraju) | Pitaj Neo može da pretražuje preko pretraživača samog Pregledača i odgovara sa linkovima ka izvorima, samo kad dozvoliš | 671; tri motora još bez broja koraka | 2 za 671 |

## 3. Šta ne uzimamo

| Šta | Zašto |
|---|---|
| AI kompanija u pregledaču (Opera Aria, Brave Leo) | nema AI iz oblaka kompanije u Neo-u |
| Brave Rewards, BAT, kripto novčanik | reklame i kripto nisu Neo |
| Besplatni „VPN" kompanije, Opera Turbo | saobraćaj ide preko servera kompanije; umesto toga Tor i tvoj WireGuard |
| Google ili pretraga sa AI odgovorima kao podrazumevana | Neo je DeGoogled; ostaje Mojeek |
| Pošta, kalendar i RSS u Pregledaču | to već rade Pismo, Kalendar i pločica Vesti |

## 4. Srpski aspekt

- Stranica **ćirilicom ili latinicom** jednim klikom (Neo ideja).
- Početni set Brzog biranja sa eUpravom, RTS-om i Mojeek-om, imena ćirilicom ili latinicom.
- Čitanje naglas srpskim Piper glasom.
- Prepoznaje srpske prevarne stranice (lažne nagrade, „paket čeka") u 1.1.
- WireGuard da dijaspora stigne do svog Neo računara u Srbiji.

## 5. Promocija, video i demo (plan, nije renderovano)

Videi i HTML demoi se renderuju samo na milestone (pravilo renderovanja), pa je ovo plan za sledeći.

| Materijal | Šta | Gde |
|---|---|---|
| README | kratak odeljak o Pregledaču sa parolama i ovom tabelom | [README.sr.md](../README.sr.md) |
| Promocija | par parola u listi Neo Zen parola | [NEO-ZEN.sr.md](NEO-ZEN.sr.md) odeljak 2 |
| Video *Pregledač: mirno pregledanje, tvoja pravila* (60 do 90 s, SR i EN, engleski video sa engleskim slikama) | scenario ispod | renderuje se na sledećem milestone-u |
| HTML demo *neo-pregledac* | jedna strana: brojač Štita, promena motora na stranici koja ne radi, prekidač ćirilica/latinica, Brzo biranje | renderuje se na sledećem milestone-u |

**Scenario videa (SR; engleski video ima iste kadrove sa engleskim tekstom):**

| Vreme | Slika | Tekst na ekranu |
|---|---|---|
| 0:00 | Neo radni sto, Dijana otvara Pregledač iz Neo menija | *Jedan Pregledač.* |
| 0:08 | Stranica koja ne izgleda dobro; Pregledač menja motor u kartici | *Motor za stranicu, ne stranica za motor.* |
| 0:20 | Dugme Štit broji blokirane pratioce; kolačić-baner nestaje sam | *Privatnost od prvog dana.* |
| 0:32 | Meni pretrage: Mojeek, DuckDuckGo NoAI, SearXNG | *Pretraga bez AI odgovora. Nikad Google kao podrazumevani.* |
| 0:42 | Kartice sa strane, dve stranice jedna pored druge, Brzo biranje sa eUpravom i RTS-om | *Tvoje kartice, po tvome.* |
| 0:54 | Stranica prelazi sa ćirilice na latinicu jednim klikom | *Ćirilica ili latinica, jednim klikom.* |
| 1:02 | Vremenska linija 1.0 → 1.1 → 1.2 (Tor prozor, WireGuard, tri motora) | *1.0 je današnji plan, 1.1 i 1.2 slede.* |
| 1:12 | Neo logo sa Dijanom | ***Kraj ratova pregledača. Mirno pregledanje, tvoja pravila.*** |

Inspirisano sa: Odyssey Web Browser (MorphOS, 2008), Microsoft Edge IE režim (2021), Brave (2019), Vivaldi (2016), Opera (1995), Zen Browser (2024), Mojeek (2004), DuckDuckGo NoAI (2025), /e/OS (2020).

## 6. Odluka: ime Pregledača (17. decembar 2026)

Vlasnik je odlučio (17. decembar 2026): Pregledač se na engleskom zove **Voyager**, a na srpskom **Putnik**. Jedan program, dva imena, kao drugi Neo programi (Gramofon / Gramophone, Ormar / Cabinet). U start meniju, pull-down menijima, Pomoći i Neo DOS-u (`PUTNIK`, EN `VOYAGER`) ime prati jezik sistema.

| Gde | Engleski | Srpski |
| --- | --- | --- |
| Ime programa, start meni, naslovna traka | Voyager | Putnik |
| Neo DOS komanda | `VOYAGER` | `PUTNIK` |
| Docs i promocija | Voyager (the Neo browser) | Putnik (Neo pregledač) |

**Inspirisano:** Voyager (Oliver Wagner, VaporWare, Amiga, 1997, proveriti). Provera imena (žigovi, drugi projekti sa imenom Voyager) ostaje da se uradi pre javnog izdanja; odluka važi dok ta provera ne kaže drugačije.

### Omaž Voyager-u

Voyager je bio veb pregledač za Amigu, koji je 1995. započeo **Oliver Wagner** (VaporWare) i razvijao ga zajedno sa **Davidom Gerberom** (zapek). Voyager 3 je najavljen 1999. (stabilna 3.3.125 u aprilu 2000) i radio je na AmigaOS-u, MorphOS-u (gde je dolazio uz sistem) i CaOS-u. Prikazivao je HTML 3.2 i deo HTML 4, sa okvirima, JavaScript-om, SSL-om i Flash-om, a kritičari su hvalili brze tabele i JavaScript. Oliver Wagner je preminuo 2016; 18. oktobra 2017. David Gerber je objavio izvorni kod pod GPL licencom. Istorijski kod je na [github.com/zapek/Voyager](https://github.com/zapek/Voyager), a razvoj se nastavlja na [github.com/amigazen/Voyager](https://github.com/amigazen/Voyager), gde je izašla nova verzija (verziju i licencu proveriti). Neo te repozitorijume koristi **samo kao referencu za ideje**; kod se ne kopira.

| Iz Voyager-a | U Neo Putniku / Voyager-u | Korak |
| --- | --- | --- |
| Animirani logo na traci alata koji se pokreće dok se strana učitava (V³ pod MUI-jem; tačan izgled proveriti) | Mala **platinasta kugla koja se vrti** u uglu trake alata dok se strana učitava, mirna kad je gotovo; u Mirnim efektima samo menja boju | 876 |
| Ime i ljudi | Pomoć › O Putniku: *„Ime po Voyager-u za Amigu (VaporWare, 1995). U spomen na Olivera Wagnera, uz zahvalnost Davidu Gerberu.”* | 876 |
| Brz na slabim mašinama, brze tabele | **Retro prikaz** za slabe PC-jeve i stare strane (ispod) | 877 |
| ARexx port za skripte u pregledaču | Radnje Putnika kao Lux portovi (`neo-lux.library`, korak 864) | 864 |
| Podešavanja po sajtu, keš slika, lista preuzimanja | već u koracima 700 do 707 | 700 do 707 |

### Izgled Voyager-a i zasluge u O programu

**Referenca: Voyager • Next Generation 2.10 (10. februar 1997), vlasnikov snimak ekrana od 17. decembra 2026.** Prozor, odozgo nadole:

| Deo | Voyager 2.10 | U Neo Putniku / Voyager-u |
| --- | --- | --- |
| Traka dugmadi | Velika siva MUI dugmad sa ikonom i natpisom: Back, Forward (plavi trouglovi), Home, Reload, Images, Find, Print, Stop | raspored trake *Klasični Voyager* (Podešavanja › Putnik › Traka alata), sa našim ikonama u aktivnom Neo izgledu; podrazumevani raspored ostaje kao u 700 do 703 |
| Logo, gore desno | Trougaono „V” sa kuglom, animirano dok se strana učitava | Korak 876: naše trougaono „V” sa **platinastom kuglom koja se vrti**, nacrtano u Neo-u, ne originalna grafika |
| Red za adresu | Polje *Location:*, dugme za pretragu i *Add* (obeleživač) | isti red; *Dodaj* stavlja stranu u Brzo biranje (702) |
| Red Fastlinks | Red male korisničke dugmadi sa natpisom i adresom (Vapor, AT, Amiga Web, Amigaworld, Alta Vista, Archie, Yahoo, News) | **Brze veze** kao opcioni red ispod adrese, popunjen iz Brzog biranja; srpski početni skup (eUprava, RTS, Mojeek…) |
| Strana | Siva MUI pozadina, bitmap fontovi u stilu Topaz-a | Retro prikaz iz koraka 877 ima isti osećaj |
| Statusna traka | *Document done.* levo, naslov strane i polje napretka desno | ista podela; polje napretka prati traku napretka teme |

**Voyager 3.x:** 17. decembra 2026 nije mogao da se proveri nijedan javni snimak verzije 3.x (Wikipedia, amiga-news.de i arhivirano uputstvo za Voyager opisuju funkcije i podešavanja, ne izgled). Voyager 3 je najavljen u maju 1999, stabilna 3.3.125 izašla je 16. aprila 2000, a alfa 3.3 iz avgusta 2000 donela je nov engine za raspored. Uputstvo iz tog vremena navodi Fastlink dugmad sa natpisom i adresom, komande dugmadi (ARexx) i MUI podešavanja boja i fontova, pa pretpostavljamo da raspored iznad važi i za 3.x. **Proveriti** prema izdanju na amigazen/Voyager ili vlasnikovoj kopiji, i to samo kao referencu za opis; grafika se ne kopira.

**Zasluge u Pomoć › O Putniku (Neo):**

> Ime po **Voyager-u** za Amigu, autor **Oliver Wagner** (VaporWare, od 1995), kasnije razvijan sa **Davidom Gerberom** (zapek), izvorni kod pod GPL licencom od 2017. U spomen na Olivera Wagnera.
> Voyager je stajao na **MUI-ju** **Stefana Stuntza**; **Bookmarks.mcc, Listtree.mcc i Busy.mcc** napravio je **Klaus „kmel” Melchior**; **Textview.mcc** **E. P. Pritchard**; slike dugmadi i originalnu animaciju **Robert „Devo” Bradman**. Neo Putnik je nov program i ne koristi njihov kod ni grafiku; ovo je naša zahvalnost.

Ova imena se slažu sa onim što docs već kažu (Oliver Wagner, VaporWare, 1995; David Gerber za kasnije verzije i GPL izdanje 2017; MUI Stefana Stuntza u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) i stranama o Neo Kit-u). Ekran 2.10 zahvaljuje i listi testera po nadimcima; Neo tu listu ne ponavlja.

### Retro prikaz: veb od 1997. do 2003.

Opcioni režim po kartici (Prikaz › *Retro prikaz*, Neo DOS `PUTNIK RETRO <adresa>`): strana se crta kako ju je crtao pregledač tog vremena, HTML 3.2 i 4 sa CSS 1 i 2, podrazumevano bez JavaScript-a, okviri i tabele kao tada, fontovi Topaz i Workbench, po želji 256 boja sa ditheringom i prozor 800 × 600. Za: stare i arhivirane strane (dugme *Wayback Machine* otvara stranu kakva je bila u izabranoj godini), lične strane iz vremena Amige i jugoslovenskog interneta, ljubitelje retro računara i veoma slabe PC-jeve gde je pun engine pretežak. Engine: jezgro **NetSurf-a** (HTML 4, CSS 2.1, sopstvene male biblioteke; GPL-2.0 i MIT, proveriti), koje i danas radi na Amigi, kao treći, mali engine pored WebKit-a i drugog engine-a; bez novog programa.

**Inspirisano:** Voyager (Oliver Wagner i David Gerber, VaporWare, Amiga, 1995 do 2002, GPL 2017); AWeb (Yvon Rozijn, Amiga, 1996, kasnije otvoren kod, proveriti); NetSurf (RISC OS, 2002, kasnije mnoge platforme); Wayback Machine (Internet Archive, 2001).

### Kod (17. decembar 2026, prvi deo koraka 876)

Neo DOS `PUTNIK` (EN `VOYAGER`) i Pomoć › *O Putniku (Voyager)*: platinasta kugla (kugla na kvadrate, osvetljena odozgo levo, šesnaest okreta; `PUTNIK BALL` pokazuje četiri) i *O Putniku* sa poreklom imena, *U spomen na Olivera Wagnera. Hvala Davidu Gerberu.* i dva linka ka izvornom kodu, samo kao izvor ideja. Kugla na traci alata dok se strana učitava stiže sa samim pregledačem (koraci 251 do 257, 700 do 707). `user/neodos/src/voyager.rs`.

## 7. Uvoz iz drugih pregledača (koraci 1114 do 1117, 23. decembar 2026)

| Odakle | Šta ulazi | Korak | Verzija |
| --- | --- | --- | --- |
| Bilo koji pregledač (fajl za izvoz) | obeleživači iz HTML-a, lozinke iz CSV-a u Keyring | 1114 | 1.0 |
| Firefox | obeleživači, istorija; lozinke uz glavnu lozinku | 1115 | 1.0 |
| Chrome, Vivaldi, Edge, Brave | obeleživači, istorija, Brzo biranje; lozinke kroz CSV (Windows ih zaključava) | 1115 | 1.0 |
| Safari | obeleživači, istorija, Lista za čitanje; lozinke kroz CSV | 1116 | 1.1 |
| IBrowse, Amiga Voyager, AWeb, MorphOS Wayfarer, Odyssey, OWB | obeleživači (hotlist), istorija gde postoji | 1117 | 1.1 |

Gde: Putnik › Datoteka › *Uvezi…*; Neo DOS `PUTNIK UVEZI` (EN `BROWSER IMPORT`); isto u Neo BASIC-u. Sve ostaje na računaru; uvoz pokaže šta ulazi pre nego što počne. Stara kodiranja (Latin-2, Windows-1250 i 1251, ISO 8859-1) postaju UTF-8, pa srpska imena na ćirilici i latinici ostaju ispravna.

Inspirisano: Netscape fajl obeleživača (Netscape, 1995), Firefox Import Data (Mozilla, 2004), Windows Easy Transfer (Microsoft, 2007), Apple Migration Assistant (2003), IBrowse (Amiga, 1997).
