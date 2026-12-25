# Prva pomoć: recovery mod bez backupa particije

[English](RECOVERY.md) · **Srpski** · Analiza, 3. decembar 2026. Sve na ovoj strani je **[1.0]**. Vlasnik je odobrio korake 504 do 507 3. decembra 2026; kod još nije pisan.

**Pitanje:** da li za krajnji recovery mod postoji bolje, lakše i manje rešenje od backupa cele particije, i da li backup particije treba da ostane kao izbor korisnika?

**Kratak odgovor:** da. Pošto je sistem (`SYS:`) potpisan sloj samo za čitanje sa A/B kopijama ([ADVANCED.md](ADVANCED.sr.md), X17 i Renewal), recovery ne mora da čuva sistem uopšte. Dovoljan je mali **slot za Prvu pomoć sa Neo DOS-om** (oko 256 MB) koji vraća sistem iz druge A/B kopije, sa USB sticka ili sa mreže, a podatke korisnika ne dira. Backup particije ostaje, ali samo kao napredni izbor u Vremeplov Spas (korak 364, [BACKUP.sr.md](BACKUP.sr.md)), isključen po difoltu.

## Poređenje opcija

| # | Opcija | Mesto na disku | Vreme (referentni PC, NVMe) | Rizik | Šta ostaje sačuvano |
| --- | --- | --- | --- | --- | --- |
| A | **Backup particije** (slika zauzetih blokova, zstd, plus GPT) | oko 55-70% zauzetog prostora; 80 GB zauzeto daje oko 45-55 GB | snimanje i vraćanje 5-30 min, zavisi od cilja (USB stick oko 100 MB/s, USB SSD 400+ MB/s) | **visok**: vraćanje briše sve što je novije od slike, vraća i stare greške; treba disk iste ili veće veličine | sve, ali samo stanje od dana snimanja |
| B | **Obnova sistema iz ISO slike** (NBPOS USB stick) | 0 na disku; stick 32 GB (ISO danas 19 MB, za 1.0 procena 2-4 GB) | 2-5 min | nizak: piše samo potpisani `SYS:`, potpis se proverava | `ENVARC:`, `DOCS:`, Sto; programi se vraćaju sa liste |
| C | **Minimalni recovery sa Neo DOS-om** (poseban slot, Prva pomoć) | oko 256 MB rezervisano (danas Fortress i Neo DOS staju u oko 20 MB; ostatak za NVMe, USB, mrežu i Wi-Fi firmware) | start 3-5 s; prebacivanje na drugu A/B kopiju ispod 1 min; provera `SYS:` oko 30 s | vrlo nizak: slot je potpisan i samo za čitanje, ništa ne piše bez dve potvrde | sve korisničko; može i da izvuče `DOCS:`/`ENVARC:` u `.timetrip` fajl |
| D | **Snapshot fajlova u `ENV:` ili `TEMP:`** | KB do nekoliko MB (10 verzija po programu u `ENVARC:`) | sekunde | ne popravlja sistem koji ne startuje; **`TEMP:` je u RAM-u i prazni se pri restartu**, pa tu snapshot ne preživi pad | samo podešavanja; to već radi korak 278 |
| E | **Reinstalacija iz paketa** (Renewal i Treasury preko mreže) | 0 trajno; keš preuzimanja 1-4 GB | 10-40 min, zavisi od mreže | srednji: treba mreža i drajver mrežne kartice u recovery-ju; zavisi od servera | `ENVARC:`, `DOCS:`, Sto; programi se ponovo preuzimaju |

**Preporuka (dopunjena 3. decembra 2026): C, B i D zajedno**, kao jedna automatska lestvica pokušaja (vidi ispod), sa C kao recovery modom, sa izvorima sistema ovim redom: druga A/B kopija na disku, pa USB stick (B), pa mreža (E). D ostaje kao postojeći sloj za podešavanja, ne kao recovery. A ostaje kao **izbor korisnika uz objašnjenje i pristanak na zauzeće prostora** u Vremeplov Spas, isključen po difoltu, u crvenom okviru, za one koji žele kompletnu sliku pre rizičnog zahvata (npr. ručno particionisanje).

Isto kao tekst: backup particije (A) zauzima oko 45-55 GB za 80 GB zauzetog prostora, traje 5-30 minuta i ima najveći rizik jer vraća staro stanje i briše novije fajlove, ali čuva sve od dana snimanja. Obnova iz ISO slike (B) ne zauzima disk, traje 2-5 minuta, rizik je nizak, a čuvaju se podešavanja, dokumenti i Sto. Minimalni recovery sa Neo DOS-om (C) zauzima oko 256 MB, startuje za 3-5 sekundi, rizik je vrlo nizak i čuva sve korisničko. Snapshot u `ENV:` ili `TEMP:` (D) je mali i brz, ali ne popravlja sistem koji ne startuje, a `TEMP:` se briše pri restartu. Reinstalacija iz paketa (E) ne zauzima disk trajno, traje 10-40 minuta i zavisi od mreže. Preporučujemo C, a A zadržavamo kao napredni izbor.

## Zašto C, a ne backup particije

1. **Sistem nikad ne treba backup.** `SYS:` je potpisan, samo za čitanje, i ima A/B kopiju. Kvar sistema se popravlja zamenom kopije, ne vraćanjem stare slike.
2. **Podaci su mali i već čuvani.** `ENVARC:` ima 10 verzija po programu (korak 278), a Vremeplov čuva `DOCS:`, `ENVARC:` i Sto u `.timetrip` fajlu (koraci 361-363).
3. **Slika particije stari.** Svaki dan posle snimanja je izgubljen pri vraćanju, a vraćaju se i stare greške.
4. **256 MB umesto desetina GB**, i bez posebnog diska iste veličine.

## Automatska obnova, korak po korak (dopuna vlasnika, 3. decembar 2026)

Vlasnik želi što više mogućnosti, a obnovu brzu i automatsku, iz više izvora. Zato Prva pomoć, `ENV` snapshot i obnova iz ISO instalacije rade kao **jedan proces**: pokušava se korak po korak, od najbržeg i najmanjeg, dok sistem ne krene. Posle svakog pokušaja sistem se startuje i proverava; ako uspe, lestvica staje i Dijana kaže koji je korak pomogao.

| Korak | Pokušaj | Izvor | Vreme | Dodatno mesto | Šta se menja |
| --- | --- | --- | --- | --- | --- |
| 1 | **Podešavanja kao poslednji put kad je radilo** | `ENVARC:` snapshot iz poslednjeg uspešnog starta (10 verzija po programu, korak 278) | sekunde | 0 (već postoji) | samo podešavanja; sadašnja idu u stranu, ne brišu se |
| 2 | **Bezbedan start** | isti sistem, bez start stavki, podrazumevani izgled (X2) | 5-10 s | 0 | ništa; samo se ne pokreću dodaci |
| 3 | **Prethodni sistem (A/B)** | druga kopija `SYS:` na disku | ispod 1 min | 0 (već postoji) | aktivna kopija sistema |
| 4 | **Obnova iz ISO instalacije** | NBPOS USB ključ, ili lokalna kopija ISO-a ako ju je korisnik uključio | 2-5 min | 0 sa ključem; 2-4 GB za lokalnu kopiju (po izboru) | samo `SYS:`, potpis se proverava |
| 5 | **Obnova sa mreže** | Renewal i Treasury | 10-40 min | keš 1-4 GB, privremeno | `SYS:` i programi sa liste |
| 6 | **Stani i pitaj** | Prva pomoć sa Neo DOS-om | odmah | 0 | ništa: nudi *Spasi moje fajlove* i opcije ispod |

Isto kao tekst: prvo se vraćaju podešavanja iz poslednjeg uspešnog starta (sekunde, bez dodatnog mesta), pa bezbedan start (5-10 sekundi), pa prethodni sistem iz A/B kopije (ispod minuta), pa obnova iz ISO instalacije sa ključa ili iz lokalne kopije ako je korisnik uključi (2-5 minuta), pa obnova sa mreže (10-40 minuta). Ako ništa ne uspe, Prva pomoć staje i pita korisnika. Lestvica nikad ne dira `DOCS:` ni Sto.

- **Kad kreće sama:** posle tri neuspela starta zaredom. Korisnik može da je isključi ili da skrati lestvicu (Podešavanja › Ovaj računar › Prva pomoć).
- **Svaki korak i ručno:** u meniju Prve pomoći svaki pokušaj je i posebna stavka, pa korisnik bira koji hoće, bez lestvice (`FIRSTAID AUTO`, `FIRSTAID STEP 3`).
- **Dnevnik:** svaki pokušaj se upisuje u `BOOTLOG` i u kratak izveštaj koji Dijana pokaže posle starta.

### Opcije koje traju dugo ili zauzimaju mnogo mesta: samo uz pristanak

Ove opcije nisu deo automatske lestvice. Korisnik ih uključuje sam, posle kratkog objašnjenja koje kaže **koliko mesta zauzimaju i koliko traju**, i potvrđuje pristanak na zauzeće prostora:

| Opcija | Zauzeće | Vreme | Zašto bi je neko uključio |
| --- | --- | --- | --- |
| **Lokalna kopija ISO instalacije** | 2-4 GB (procena za 1.0) | 2-5 min za obnovu | korak 4 radi i bez USB ključa i mreže |
| **Slika particije** (Vremeplov Spas, korak 364) | 55-70% zauzetog prostora (80 GB zauzeto, oko 45-55 GB) | 5-30 min | potpuna slika pre rizičnog zahvata, npr. ručnog particionisanja |
| **Više `ENVARC:` snapshota** (više od 10 po programu) | nekoliko MB do stotinak MB | sekunde | duža istorija podešavanja |

Ekran pristanka primer: *„Slika particije će zauzeti oko 48 GB na disku USB1 (Samsung T7, 1 TB). Snimanje traje oko 12 minuta. Vraćanje briše sve što je novije od slike. Pristajem / Ne sada."*

## Kako Prva pomoć radi

- **Ulaz:** drži **Esc** na Neo splash ekranu, stavka **Prva pomoć** u boot meniju (X2); automatski posle tri neuspela starta zaredom (ideja Android A/B i ChromeOS).
- **Ekran:** Neo DOS sa jednostavnim menijem od pet stavki, i ikona **zelenog krsta** (ISO 7010 znak za prvu pomoć). **Crveni krst se ne koristi**, jer je zaštićen Ženevskim konvencijama.
- **Stavke i Neo DOS komande (`PRVAPOMOC` je srpski alias za `FIRSTAID`):**
  1. *Startuj prethodni sistem*: `SYSSWAP` (A/B).
  2. *Proveri sistem*: `SYSCHECK` (potpis i heš `SYS:`).
  3. *Obnovi sistem*: `RENEW FROM USB0:` ili `RENEW FROM NET:` (B ili E).
  4. *Spasi moje fajlove*: `RESCUE DOCS TO USB0:` (pravi `.timetrip` iz `DOCS:`, `ENVARC:` i Stola).
  5. *Vrati podešavanja na fabrička* za jedan program ili sve: `ENV RESET` (stara podešavanja idu u stranu, ne brišu se).
- **Napredno (crveni okvir):** Vremeplov Spas, slika particije i GPT (opcija A), dve potvrde kao u Instaleru.
- **Novo pravilo za funkcije:** Prva pomoć dobija ikonu u start meniju i stavku u pull-down meniju (*Sistem › Prva pomoć...*), koja objašnjava kako se ulazi pri startu i nudi *Restartuj u Prvu pomoć*.

## Srpski aspekt

- **Ime:** *Prva pomoć* (EN *First Aid*). Pomoćni ekran: „Hitna 194 je za ljude, Prva pomoć je za računar." (194 je broj Hitne pomoći u Srbiji.)
- Dijana kao dežurna sestra na ekranu Prve pomoći, sa zelenim krstom (crtamo je mi).
- Poruka posle uspešne obnove: „Preživeli smo i gore." (radna verzija, za potvrdu vlasnika).

## Inspired by

| Izvor | Platforma, godina | Šta uzimamo |
| --- | --- | --- |
| macOS Recovery (Recovery HD) i Internet Recovery | Mac OS X 10.7 Lion, 2011 | mali recovery deo na disku i obnova sistema sa mreže |
| Windows Recovery Environment (WinRE) | Windows Vista, 2007 | automatski ulaz posle neuspelih startova |
| Android A/B (seamless) ažuriranja | Android 7.0, 2016 | povratak na drugu kopiju sistema |
| ChromeOS recovery stick i Powerwash | ChromeOS, oko 2011 (za proveru) | obnova sa sticka, podaci odvojeni od sistema |
| Haiku boot opcije i ranija stanja paketa | Haiku R1/beta1, 2018 (za proveru) | start iz ranijeg stanja sistema iz boot menija |
| AmigaOS Kickstart u ROM-u i Early Startup Control | Amiga, 1985 i 1990 | sistem koji se ne može pokvariti, meni pri startu |
| Fedora Silverblue (OSTree) | Fedora 2018 | rollback cele kopije sistema |

## Koraci 504 do 507 (odobreno 3. decembra 2026)

| Korak | Šta |
| --- | --- |
| 504 | Slot Prve pomoći: potpisan, samo za čitanje, oko 256 MB; Instaler ga pravi; stavka u boot meniju; automatska lestvica obnove (ENVARC: snapshot, bezbedan start, A/B, ISO, mreža) posle 3 neuspela starta |
| 505 | Neo DOS: `FIRSTAID`/`PRVAPOMOC`, `SYSCHECK`, `SYSSWAP`, `RENEW FROM USB0:/NET:`, `RESCUE DOCS TO`, `ENV RESET`, `FIRSTAID AUTO`/`FIRSTAID STEP n` |
| 506 | Prozor Prve pomoći (zeleni krst, Dijana), ikona u start meniju, stavka u pull-down meniju, ekrani pristanka za lokalnu kopiju ISO-a i sliku particije, help SR i EN |
| 507 | Testovi u QEMU (pokvaren `SYS:`, pokvarena podešavanja, tri neuspela starta, svaki korak lestvice) i lista za REAL-PC-TEST |

Procena: oko **4 čoveko-meseca**. Vremeplov Spas (korak 364, [BACKUP.sr.md](BACKUP.sr.md)) ostaje kakav jeste, sa slikom particije kao naprednim izborom.

## Kad nestane struje, kad pukne program, kad stane sam Neo (25. decembar 2026)

Vlasnik: *„Upisati i iskoristiti za promo, uz ograde koliko je Neo efikasan u slučaju nasilnog prekida/pada struje a kako u slučaju pucanja programa ili OS-a.”* Pravilo uz Neo Zen 8: **vraćaš se tamo gde si stao** (korak 1418).

| Šta se desilo | Šta se vraća danas | Šta dodaje korak 1418 (1.0) | Ograda |
|---|---|---|---|
| **Nestanak struje** ili izvučen kabl | Neo kreće od najnovijeg dobrog snimka (korak 698, svakih 5 minuta podrazumevano, dve kopije naizmenično sa kontrolnim zbirom): podešavanja (`ENV:`), aliasi, prompt, poslednji otkucani redovi i spisak otvorenih programa; *Posle nestanka struje: vraćen poslednji automatski snimak* | otvoreni dokumenti, mesta kursora i prozori; nesačuvan tekst se čuva svakih nekoliko sekundi u kopiji `.neo-keep` pored fajla | gubi se ono posle poslednjeg snimka (oko 5 minuta, najmanje 1); fajl koji se upravo tada pisao može da se pokvari, njegova ranija kopija je u Vremeplovu; `RAD:` u memoriji posle nestanka struje uvek nestaje; za sada provereno samo u QEMU-u, ne na pravom računaru |
| **Pukne program** (Pero, NeoFilm, igra) | ode samo taj program: svaki program ima svoju memoriju, Kosač kaže koji, zašto i gde (`GURU`); sto i ostali programi rade dalje; Pero, Gramofon i editor Neo DOS-a pamte mesto (`AUTOSAVE`, korak 1304) | program može ponovo da se pokrene na istom mestu, sa sklonjenim tekstom | dok 1418 nije kodiran, može da se izgubi ono što je otkucano posle poslednjeg automatskog čuvanja tog programa |
| **Stane sam Neo** (stop kernela, *Software Failure*) | miran prozor *Software Failure* sa brojem; posle restarta Neo se vraća od najnovijeg snimka, kao posle nestanka struje | isto kao kod nestanka struje, sa dokumentima | drajveri još žive u kernelu (USB, zvuk, diskovi), pa greška drajvera može da zaustavi ceo sistem; njihovo odvajanje je u planu (specifikacija 12b) |
| **Računar se zamrzne** | tri prsta držana 2 s prvo snime pa restartuju (korak 697); izlaz u nuždi levi Shift + desni Shift + Esc restartuje odmah | ništa više | izlaz u nuždi ništa ne snima, služi za zamrznut računar; gubi se ono što nije bilo u snimku |
| **Običan restart** | sve što Neo DOS čuva vraća se odmah (korak 697, topli restart 616) | i dokumenti i prozori | nema |

### Rečenice za promo (uvek sa ogradom ispod)

- ***„U slučaju nestanka struje ste 5 minuta nazad gde ste stali.”*** Ograda: *podrazumevano; 1 minut ako tako podesiš; provereno u QEMU-u, pravi računari slede.*
- ***„Pukne program, Neo ostaje.”*** Ograda: *svaki program ima svoju memoriju; greška u drajveru još može da zaustavi sistem.*
- ***„Tri prsta više ne brišu posao.”*** Ograda: *drže se 2 sekunde; tasteri za nuždu ništa ne snimaju.*
- ***„Vraćaš se tamo gde si stao.”*** Ograda: *dokumenti i prozori dolaze sa korakom 1418 u 1.0.*
- **Runda 53 (prvi deo koraka 1418):** Pero sada na svakih 5 sekundi čuva nesačuvan tekst pored fajla (`<fajl>.neo-keep`), a posle nestanka struje sledeći start kaže šta je ostalo otvoreno; `SESIJA NAZAD` ga otvara sa kursorom gde je bio. Za sada probano samo u QEMU-u. Ostali programi i mesta prozora dolaze sledeći.

Nikad ne obećavamo *ništa se nikad ne gubi*: Neo obećava da izgubi što manje i jasno kaže šta se vratilo i od kada.
