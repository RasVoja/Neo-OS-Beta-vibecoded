# Fer ograničenja: gde Neo ne može da pobedi u 1.0 i kako ih slobodan softver ublažava

**31. decembar 2026. Ništa ovde još nije kodirano.** Predlozi FL-1 do FL-16 usvojeni su iste večeri (vlasnik: *„Ubaciti sve što možemo u OS, pošteno navesti ograničenja“*) kao **koraci 1768 do 1783**, zajedno sa spiskom šta ne radi i prijavama iz sistema (koraci 1761 do 1767) u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Sam spisak: **[WHAT-DOES-NOT-WORK.sr.md](WHAT-DOES-NOT-WORK.sr.md)**. English: [FAIR-LIMITS.md](FAIR-LIMITS.md).

Vlasnik je pitao (31. decembar 2026): *„Šta možemo uz pomoć FLOSS softvera još da uradimo da ova mana bude što manje izražena, ako već ne možemo da je uklonimo? Upisati fer ograničenja u readme, docs i promo.“*

Četiri stvari u kojima Neo Boing Platinum OS 1.0 ne može da se izjednači:

1. **broj programa**,
2. **igre sa anti-cheat zaštitom**,
3. **najnoviji hardver od prvog dana**,
4. **pregledač ravan Chrome-u**.

Plan na njih odgovara Linux kutijom, Flatpak-om i poštenim oznakama, ne obećanjima. Ova strana ide korak dalje: za svako ograničenje, koji slobodan put (Linux kutija, Flatpak, Wine i Proton, upstream, Mesa, Vulkan, Firefox i Gecko, WebKit) ga smanjuje, šta ostaje, srpski ugao i šta kažemo krajnjem korisniku.

## Pregled

| Ograničenje | Zašto ne može da se ukloni u 1.0 | Slobodan put koji ga smanjuje | Šta ostaje tačno |
| --- | --- | --- | --- |
| Broj programa | Nov OS nema svoju biblioteku programa; to su godine rada, ne meseci | Linux kutija sa Flatpak-om (Flathub), Wine za Windows programe, Android soba Waydroid (1.1), veb programi u Putniku, strana *Umesto* (1195) | Mnogi programi rade u kutiji, ne izvorno; neki Windows programi nikad neće raditi |
| Igre sa anti-cheat-om | Anti-cheat u kernelu traži Windows kernel; samo proizvođač igre može da dozvoli drugi sistem | Proton kroz Steam u Linux kutiji (1.2), Heroic i Lutris, otvorene mrežne igre, dual boot (673) | Igre čiji proizvođač blokira Linux ne rade u Neu. Za njih Windows na drugom disku |
| Najnoviji hardver od prvog dana | Drajveri dolaze od proizvođača čipova i Linux kernela, obično nedeljama ili mesecima posle izlaska | Linux domen drajvera sa svežim kernelom, Mesa, linux-firmware, fwupd i LVFS, siguran rezervni ekran | Potpuno nova kartica ili Wi-Fi čip može da traži ažuriranje pre nego što proradi do kraja |
| Pregledač ravan Chrome-u | Neki sajtovi se prave i proveravaju samo za Chrome; zaštita za strim (Widevine) je zatvorena | WebKit (1.0) sa drugim motorom po kartici (251), Firefox (Gecko) u Linux kutiji, ungoogled Chromium kao poslednja rezerva | Nekim sajtovima treba drugi motor; zaštićen strim traži zatvoren dodatak koji korisnik sam preuzme |

## Poštene oznake, jedan skup za ceo sistem

Svaki program, igra, uređaj i sajt koji pokazuju Riznica, Arkada, spisak hardvera ili Putnik dobija jednu od pet oznaka. Iste reči i iste boje svuda.

| Oznaka (SR) | Label (EN) | Značenje | Boja |
| --- | --- | --- | --- |
| Izvorno | Native | Napisano za Neo | bez boje (Neo) |
| Radi | Works | Provereno u Linux kutiji, Wine-u ili Android sobi, bez poznatih problema | zelena |
| Radi uz napomenu | Works with a note | Radi, uz napomenu šta fali (zvuk, meni, igra preko mreže) | žuta |
| Ne radi | Does not work | Provereno, ne pokreće se; Neo kaže zašto i nudi *Umesto* ili Windows start | crvena |
| Neprovereno | Not checked | Niko ga još nije probao na Neu | siva |

Boje poverenja u naslovnoj traci (korak 359) ostaju kakve jesu; ove oznake govore *da li radi*, ne *odakle dolazi*.

## 1. Broj programa

**Šta je tačno.** Neo 1.0 ima svoje programe za radni sto (Ormar, DreamCatcher, Pero, Gramofon i drugi). Sve ostalo dolazi iz slobodnih projekata u Linux kutiji, pod Neo imenima (NeoPhoto, NeoFilm, Album).

| Slobodan put | Šta daje | Već u planu | Nov predlog |
| --- | --- | --- | --- |
| Flatpak (Flathub) u Linux kutiji | Hiljade Linux programa, svaki u svom pesku | Linux kutija, 632 (Wayland), 723-727 (Neo izgled), 878-884 (grupe, Riznica) | **FL-1** svaki Flathub program u Riznici dobija jednu od pet oznaka, iz izveštaja testera (691, 810) |
| Wine u Linux kutiji | Mnogi stariji i jednostavniji Windows programi | Pomenut u FEATURES (Most na ARM-u) | **FL-2** profil *Windows program*: jedan Wine prefiks po programu, Neo prozor i naslovna traka, poštena oznaka, Neo DOS `WINE START` |
| Waydroid + microG | Android programi sa F-Droid-a | Android soba 874 (1.1) | ništa, ostaje kako je planirano |
| Veb programi u Putniku | Kancelarija, pošta, mape i državni sajtovi kao prozori | Putnik 894 | **FL-3** *Zadrži kao program*: sajt dobija svoju ikonu i prozor (PWA), sa pravilima privatnosti Putnika |
| Strana *Umesto* | Slobodna zamena za poznat Windows program | 1195, Kofer 1565 | **FL-4** 1195 dobija srpski spisak, ispod |
| Upstream | Srpski prevod i Neo popravke idu nazad projektima, pa program u kutiji postaje bolji za sve | 787-788, UPSTREAM | ništa |

**Srpski ugao.** Programi i sajtovi koje ljudi u Srbiji zaista koriste, provereni i označeni prvi: eUprava i ePorezi (veb), e-bankarstvo banaka (veb), lična karta sa čipom i kvalifikovan potpis (PC/SC, 715-722, 1.2), srpska provera pravopisa i rastavljanje reči u Peru i LibreOffice-u, ćirilica i latinica u svakom programu iz kutije. **FL-5**: javni spisak *Radi u Srbiji* koji vode testeri, u Riznici i na sajtu.

**Za krajnjeg korisnika.** Prvo potraži program u Riznici. Ako je siv, pritisni *Probaj* (883). Ako je crven, Neo pokaže *Umesto*, a za program bez kog ne možeš, Windows start.

**Prilagođavanje.** Podešavanja › Programi › *Prikaži samo programe koji rade* (uključeno), *Prikaži neproverene*, *Prikaži Windows programe (Wine)*; u Naprednim podešavanjima, verzija Wine-a po programu.

## 2. Igre sa anti-cheat zaštitom

**Šta je tačno.** Neke mrežne igre koriste anti-cheat koji radi u Windows kernelu. Na Linuxu radi samo kad ga proizvođač igre uključi za Proton, a neki proizvođači kažu da nikad neće. Nijedan slobodan projekat to ne može da promeni; to je odluka proizvođača igre.

| Slobodan put | Šta daje | Već u planu | Nov predlog |
| --- | --- | --- | --- |
| Proton kroz Steam u Linux kutiji | Većina Windows igara za jednog igrača; mrežne igre čiji proizvođač dozvoli Proton (Easy Anti-Cheat, BattlEye kad su uključeni) | Steam u Linux kutiji 1.2, korisnik ga instalira sam | **FL-6** polica igara čita spiskove zajednice o anti-cheat-u i pokaže oznaku pre kupovine |
| Heroic, Lutris | GOG i Epic biblioteke u Linux kutiji | ništa | **FL-7** Heroic kao Flatpak na polici igara (1.2, posle Steam-a) |
| Otvorene mrežne igre | Takmičarska igra sa zaštitom na serveru: Xonotic, SuperTuxKart preko mreže, 0 A.D., Luanti, Teeworlds, Hedgewars | Paket otvorenih igara, GAMES | **FL-8** *LAN veče*: jedan prekidač pokreće lokalni server za otvorenu igru |
| Dual boot | Igre koje na Linuxu nikad ne rade | 673, Windows boot meni | **FL-9** kad je igra crvena, polica nudi *Pokreni Windows za ovu igru* |

**Srpski ugao.** Veče *Igraonica*: tradicija gradskih igraonica u Srbiji 90-ih i 2000-ih, sa otvorenim igrama na lokalnoj mreži, srpskim imenima na spisku servera i srpskim četom. Školski LAN turniri u SuperTuxKart-u ili 0 A.D.-u (uz Neo Školu, 743-747).

**Za krajnjeg korisnika.** Ako igraš igru sa anti-cheat-om u kernelu, zadrži Windows na drugom disku; Neo boot meni ga pokreće jednim tasterom. Za sve ostalo pogledaj oznaku na polici.

**Prilagođavanje.** Polica igara › *Prikaži igre kojima treba Windows* (isključeno), i po igri *Pokreći u Windows-u* kao podrazumevano.

## 3. Najnoviji hardver od prvog dana

**Šta je tačno.** Najnovije grafičke kartice, Wi-Fi i Bluetooth čipovi dobijaju pune otvorene drajvere nekoliko nedelja ili meseci pošto izađu u prodaju. Neo za većinu uređaja koristi Linux domen drajvera, pa dobija podršku kad je dobije Linux, ne ranije.

| Slobodan put | Šta daje | Već u planu | Nov predlog |
| --- | --- | --- | --- |
| Linux domen drajvera, svež kernel | Podrška za nov čip čim stigne u Linux | Plan drajvera, 633, 634 | **FL-10** dva kanala drajvera: *Stabilno* (podrazumevano) i *Najnovije* (noviji kernel i Mesa, jedan prekidač, nazad jednim prekidačem) |
| Mesa, Vulkan (RADV, ANV, NVK), Zink | Otvoreni 3D drajveri za AMD, Intel i novije NVIDIA kartice | 334-336, 649, 1256 | ništa |
| linux-firmware | Fajlovi firmvera za Wi-Fi, Bluetooth i grafiku | 625, 627 | osvežava se sa svakim ažuriranjem kanala *Najnovije* |
| fwupd i LVFS | Ažuriranje firmvera mnogih uređaja iz sistema | ništa | **FL-11** ažuriranje firmvera u Podešavanja › Ovaj računar, samo čitanje dok korisnik ne uključi |
| Siguran rezervni ekran | Radni sto se uvek pojavi: jednostavan framebuffer, softverski 3D (llvmpipe) | framebuffer, Neo RTG | **FL-12** kad kartica još nema drajver, mirna poruka *Kartica radi u osnovnom režimu; puna podrška stiže sa ažuriranjem*, sa vezom na spisak hardvera |
| Izveštaji o hardveru | Spisak proverenih uređaja koji vodi zajednica | Testerski sto 691 | **FL-13** *Neo spisak hardvera*: anoniman izveštaj jednim klikom (samo uz pristanak), pretraga pre kupovine |

**Srpski ugao.** Spisak hardvera složen po onome što se prodaje u prodavnicama u Srbiji i po laptopovima koje dobijaju škole, i srpski rasporedi tastature (latinica, ćirilica, izgled *Srbija*) provereni na svakom testiranom računaru.

**Za krajnjeg korisnika.** Pre kupovine potraži uređaj na Neo spisku hardvera, ili pokreni Neo sa USB fleša na izloženom računaru u prodavnici ako dozvole. Hardver star šest do dvanaest meseci je najsigurniji. Sa potpuno novim uređajem prebaci na kanal *Najnovije* i prati ažuriranja.

**Prilagođavanje.** Podešavanja › Ovaj računar › *Drajveri*: Stabilno ili Najnovije; Napredna podešavanja: zakači verziju kernela.

## 4. Pregledač ravan Chrome-u

**Šta je tačno.** Putnik u 1.0 koristi WebKit. Većina sajtova radi, ali neke proveravaju samo u Chrome-u, a zaštićen video (strim kao Netflix) traži Widevine, zatvoren modul koji nijedan slobodan pregledač ne sme da isporuči.

| Slobodan put | Šta daje | Već u planu | Nov predlog |
| --- | --- | --- | --- |
| WebKit (WPE) | Motor Putnika u 1.0 | 894, 700-703 | ništa |
| Drugi motor po kartici | Kad strana ne radi, otvori je u drugom motoru | 251 | **FL-14** u 1.0 drugi motor je **Firefox (Gecko) kao Flatpak u Linux kutiji**, dok Gecko ne uđe u Putnika u 1.2 |
| ungoogled Chromium | Poslednja rezerva za sajtove koji primaju samo Chrome | Chromium treći u 1.2 | kao FL-14, iz Linux kutije, nikad podrazumevan |
| Widevine | Zaštićen strim | ništa | **FL-15** Putnik pita jednom: *Ovom sajtu treba zatvoren video modul od Google-a. Da ga preuzmem?*; nikad na ISO-u, isključen dok korisnik ne kaže da |
| Upstream | Popravke WebKit-a za sajtove koji se kvare | UPSTREAM | **FL-16** svaki pokvaren sajt se prijavi WebKit-u (webcompat) sa test primerom |

**Srpski ugao.** Mesečna provera sajtova koje ljudi u Srbiji koriste: eUprava, ePorezi, RTS i RTS Planeta, glavne banke, red vožnje autobusa i vozova, prikaz ćirilice i srpsko rastavljanje reči. Rezultati idu na spisak *Radi u Srbiji* (FL-5).

**Za krajnjeg korisnika.** Ako strana izgleda pogrešno, pritisni *Otvori u drugom motoru*. Ako sajt traži baš Chrome, Putnik za taj jedan sajt nudi Chromium iz kutije. Obeleživači i lozinke ostaju u Putniku.

**Prilagođavanje.** Putnik › Podešavanja › *Motor po sajtu*; *Nikad ne pitaj za zatvorene module*.

## Tekst o fer ograničenjima: za README, docs i promo

Pravila za svaku rečenicu ispod (pravilo vlasnika: bez obećanja i bez superlativa o drugim proizvodima):

- reci šta Neo radi i šta ne radi, uz verziju;
- nikad ne nazivaj drugi proizvod gorim, sporijim ili lošim; pomeni ga samo zbog činjenice (*„traži Windows“*);
- bez „najbolji“, „najbrži“, „jedini“ ako nema izvora i datuma;
- brojevi koje nismo izmerili ne idu u promo.

**Kratak tekst (README, poslednja strana brošure, dno sajta):**

> **Fer ograničenja.** Neo je mlad sistem i veći deo 1.0 je još u planu; ono što danas ne radi navedeno je prvo, u [Šta ne radi](WHAT-DOES-NOT-WORK.sr.md). U 1.0 je planirano da Linux kutija pokreće slobodne Linux programe, ali neće svaki Windows program raditi. Igre čiji proizvođači blokiraju anti-cheat na Linuxu traže Windows, koji Neo boot meni pokreće jednim tasterom. Najnovijem hardveru može da zatreba ažuriranje pre nego što proradi do kraja. Putnik je planiran na WebKit-u, sa drugim motorom za sajtove kojima treba. Planirano je da svaki program i uređaj ima oznaku: Radi, Radi uz napomenu, Ne radi ili Neprovereno.

**Jedna rečenica (objave, kraj videa):**

> *Neo kaže šta radi, a šta ne. Pogledaj oznaku.*

**Rečenica za video (za budući video, sada se ne renderuje):** kartica od 20 s na kraju sistemskog videa sa četiri ograničenja i pet oznaka.

## Predlozi na jednom mestu

| # | Predlog | Verzija (predlog) | Okvirna veličina |
| --- | --- | --- | --- |
| FL-1 | Pet oznaka na svakom programu u Riznici, iz izveštaja testera | 1.0 | 1 č-m |
| FL-2 | Profil *Windows program* u Linux kutiji (Wine, jedan prefiks po programu) | 1.1 | 2 č-m |
| FL-3 | *Zadrži kao program* (sajt kao prozor) u Putniku | kraj 1.0 | 0,5 č-m |
| FL-4 | Strana *Umesto* dobija srpski spisak | 1.0 | 0,25 č-m |
| FL-5 | Javni spisak *Radi u Srbiji* | 1.0 | 0,5 č-m + mesečno održavanje |
| FL-6 | Oznaka za anti-cheat na polici igara | 1.2 (uz Steam) | 0,5 č-m |
| FL-7 | Heroic na polici igara | 1.2 | 0,25 č-m |
| FL-8 | Prekidač *LAN veče* za otvorene igre | 1.1 | 1 č-m |
| FL-9 | *Pokreni Windows za ovu igru* | 1.0 (na 673) | 0,25 č-m |
| FL-10 | Kanali drajvera Stabilno i Najnovije | 1.1 | 2 č-m |
| FL-11 | Ažuriranje firmvera preko fwupd-a u Podešavanjima | 1.1 | 1 č-m |
| FL-12 | Mirna poruka o osnovnom režimu za nepoznate kartice | 1.0 | 0,25 č-m |
| FL-13 | Neo spisak hardvera sa izveštajima uz pristanak | 1.1 | 1,5 č-m |
| FL-14 | Firefox i ungoogled Chromium iz kutije kao drugi motor Putnika u 1.0 | 1.0 | 1 č-m |
| FL-15 | Widevine uz jedno pitanje | 1.1 | 0,5 č-m |
| FL-16 | Pokvareni sajtovi se prijavljuju WebKit-u | 1.0 | unutar 787 |

Ukupno oko **12,5 č-m** (1.0 oko 3,75, 1.1 oko 8, 1.2 oko 0,75), sve procene. U ROADMAP-1.0 to su koraci **1768 (FL-1) do 1783 (FL-16)**, istim redom.

Inspired by: ProtonDB (zajednica, Linux, 2018); WineHQ AppDB (Wine, Linux, 2002); Are We Anti-Cheat Yet (zajednica, Linux, 2021); linux-hardware.org (Linux, 2014); fwupd i LVFS (Richard Hughes, Linux, 2015); webcompat.com (Mozilla, veb, 2014); Flathub (Linux, 2017).

## Izvori (pročitano 31. decembra 2026, proveriti ponovo pre upotrebe u promou)

- GamingOnLinux, anti-cheat novosti i vodič: <https://www.gamingonlinux.com/anticheat/updates>, <https://www.gamingonlinux.com/guides/view/anticheat-check-which-competitive-games-actually-work-on-linux-steamos/>
- It's FOSS, *Anti-Cheat: a thorny problem for Linux gamers*: <https://itsfoss.com/anti-cheat-problem-linux-gamers/>
- Flathub, *2026 Year in Review*: <https://flathub.org/en/year-in-review/2026>

Vidi i: [COMPARISON.sr.md](COMPARISON.sr.md), [IN-THE-BOX.sr.md](IN-THE-BOX.sr.md), [GAMES.sr.md](GAMES.sr.md), [BROWSER.sr.md](BROWSER.sr.md), [APP-GAPS.sr.md](APP-GAPS.sr.md).
