# Pregledač: pregled za 1.0, 1.1 i 1.2

Pregledač je program koji se najčešće otvara, pa dobija jednu stranu koja ga pokazuje celog: šta dolazi u 1.0, šta dodaje 1.1, a šta 1.2. Vlasnik je tražio ovaj pregled u README-u, promo materijalu, dokumentaciji i videu (12. decembar 2026). Ova strana **ne dodaje korake u plan**: skuplja korake koji već postoje. Detalji svake opcije, sa *Inspirisano sa*, stavkom menija i srpskim aspektom, su u [BROWSER-OPTIONS.sr.md](BROWSER-OPTIONS.sr.md) (koraci 700 do 707).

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
| **1.0** | WebKit, uz drugi motor (Servo ili Gecko) po kartici kad stranica ne radi; zajednički obeleživači, Ključar, pravila Brave | Štit po sajtu, kolačić-baneri se odbijaju sami, čisti linkovi, samo HTTPS, Zaboravi ovaj sajt | Kartice sa strane, gomile kartica, dve stranice jedna pored druge, radni prostori = Neo Projekti, Brzo biranje, Win+K brze komande, pokreti mišem, teme prate Neo izgled, uspavane kartice i ograničenja, Čitač sa čitanjem naglas, stranica ćirilicom ili latinicom | 251, 700-703 | ~7 za 700-703 (251 je u 251-257) |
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
