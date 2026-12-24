# WildOS i HarmonyOS: šta Neo može da nauči

[English](WILDOS-HARMONYOS.md) · **Srpski** · Istraživanje i predlog, 23. decembar 2026 · samo dokumentacija, ništa nije kodirano

Vlasnik je pitao (23. decembar 2026): *„Šta možemo da naučimo od WildOS i HarmonyOS?”*, i dodao: *„Focus i Gaming auto modovi”*. Ova strana čita javne izvore o **Wild OS-u** (nov Debian radni sto za ljude koji napuštaju Windows), o drugom **WildOS-u** (softver za interaktivne sobe iz laboratorije ex)situ, Université Paris-Saclay), o **OpenHarmony** (otvorena osnova koda) i o **HarmonyOS NEXT** (Huawei-jev zatvoreni komercijalni sistem na toj osnovi). Za svaku ideju pita: da li Neo da je uzme, prilagodi ili da je se kloni?

Pravila koja važe i ovde: sve je softver na običnim x86_64 i ARM računarima (**[lite]**), x86_64 prvi; bez naloga, bez oblaka kompanije i bez AI-ja iz oblaka (jedini asistent je offline Neo asistent, koraci 668-672); funkcije rastu u postojećim programima, ne kao nove aplikacije; svaka ideja ima *Inspired by* i srpski ili jugoslovenski ugao. Činjenica koju nismo potvrdili u primarnom izvoru označena je **(treba proveriti)**.

## Na prvi pogled

| Sistem | Šta je (decembar 2026) | Najbolja ideja za Neo | Šta izbeći |
| --- | --- | --- | --- |
| **Wild OS** (Wild Origins, Vels) | Debian 13 + KDE Plasma 6, radni sto u stilu Windows 11, prva beta novembar 2026, GPL-3.0 | Kartica „Šta može da dohvati” u prodavnici, tačka vraćanja pre svakog ažuriranja, strana „Umesto Windows programa”, odobravanje USB uređaja | Kopiranje Windows izgleda; skrivena Windows virtuelna mašina koja traži Windows Pro licencu |
| **WildOS** (ex)situ, LRI / Inria) | Veb softver za zidove od ekrana, interaktivne stolove i telefone u jednoj sobi, MIT | Jedan program preko zida ekrana, uz telefone i tablete | Nema šta da se izbegne; to je istraživački alat |
| **OpenHarmony** (OpenAtom fondacija) | Otvorena osnova: LiteOS ili Linux kernel, ArkUI, DSoftBus, Access Token Manager, Apache-2.0 | Scene (ne uznemiravaj, spavanje, učenje, posao, po meri), birači umesto širokih dozvola, jedan izgled za mnogo veličina ekrana | ArkTS kao jezik za Neo; drugi model aplikacija pored našeg |
| **HarmonyOS NEXT / 5 / 6** (Huawei) | Zatvoren sistem na OpenHarmony, HongMeng kernel, bez Android aplikacija | Režim igre sa malom trakom, Super Device (prevuci uređaj na drugi), nastavi posao na drugom uređaju, telefon kao džojped | HUAWEI ID za svako povezivanje, Celia AI iz oblaka, renderovanje u oblaku, zatvoren kod |

## Prvo vlasnikovo pitanje: automatski režimi Fokus i Igra

Šta pokazuju izvori:

| Izvor | Fokus / tišina | Igre |
| --- | --- | --- |
| **OpenHarmony** `@ohos.intelligentScene` (API 23, OpenHarmony 6.1, mart 2026) | Pet scena: *ne uznemiravaj, spavanje, učenje, posao, po meri*; svaka scena uključuje Ne uznemiravaj; program može da pita *da li je tišina uključena?* i *da li sam na listi dozvoljenih?* (traži dozvolu) | Nije pokriveno |
| **HarmonyOS 2 do 5** Ne uznemiravaj | Rasporedi sa ponavljanjem, izuzeci za pozive i poruke, drugi poziv sa istog broja u roku od 15 minuta zvoni (*ponovljeni pozivi*) | Nije pokriveno |
| **HarmonyOS NEXT 5.0.0.130** (mart 2025) | Režim igre uključuje Ne uznemiravaj | Mala bela traka u igri; dugi pritisak otvara Ne uznemiravaj, *blokiraj pokrete zglobom prsta*, snimak ekrana i snimanje ekrana |
| **HarmonyOS 5.0.1.130** (jun 2025, javili korisnici, nema u spisku izmena) | — | Skriveni režim performansi za igre: iz trake, preko asistenta Celia, ili ga neke igre same uključe; tvrdi se veći broj sličica i manje grejanje **(treba proveriti: koje igre ga uključuju i šta košta)** |
| **HarmonyOS NEXT nativne igre** (jul 2024) | — | GPU Turbo, AI super-rezolucija, renderovanje u oblaku, telefon kao džojped, igra prelazi sa telefona na tablet, TV i auto |
| **Wild OS** (0.1 Beta 2) | Nije opisano ni u jednom izvoru koji smo pročitali | Novi kernel, izbor NVIDIA drajvera, vođeno podešavanje anti-cheat-a, Steam jednim prekidačem; igre sa anti-cheat-om u kernelu ne rade |

Šta Neo već ima i na čemu se gradi: jedan server obaveštenja sa jednim *Ne uznemiravaj* (LOOK-AND-KIT K4), Brzi panel sa prekidačem Ne uznemiravaj (991), režim fokusa u programima Win+Shift+F (959, 1.3), profili efekata Isključeno / Mirno / Puno (425-435), CPU profili (495-503), Neo RTG GPU klase 0-3, linija energije (579), GRAB i RECORD (898), Arkada i polica igara u Riznici, Steam u Linux kutiji (1.2).

Zato ovde Neo ne treba nove programe, nego **dva sistemska režima** koji zajedno prebacuju postojeće delove, ručno ili sami:

* **Fokus**: jedan prekidač za *Rad, Učenje, Spavanje, Čitanje, Po meri*. Uključuje Ne uznemiravaj, utišava Dijanu, efekte stavlja na Mirno, može da sakrije značke na Traci, propušta samo izabrane ljude i programe, na Traci pokazuje malu lampicu. Sam se uključuje po vremenu (radnim danima od 8 do 16), po programu (Quill preko celog ekrana znači Rad), po celom ekranu, po stavci u kalendaru označenoj *zauzet* **(treba proveriti: program kalendara i korak)**, ili kad se ekran deli.
* **Igra**: sama se uključuje kad krene program sa police Igre, Arkada, Steam u Linux kutiji ili bilo koji program preko celog ekrana u isključivom režimu. Ne uznemiravaj, efekti Isključeno, CPU profil *Performanse*, najviša GPU klasa, pauziraju se poslovi u pozadini (indeksiranje, Crunch, DeLorean kopija, ažuriranja), ubrzanje miša isključeno, Win taster može da se zaključa da te ne izbaci iz igre. Mala **traka za igru** (Win+G, slobodno u main-u i u svim otvorenim PR-ovima 23. decembra 2026) daje snimak ekrana, snimanje, brojač sličica, temperaturu i *izađi iz režima igre*. Kad se igra zatvori, sve se vraća kako je bilo.

## Tabela ideja

Verzija je Neo izdanje koje predlažemo: 1.0 (prvo puno izdanje), 1.1, 1.2 ili 1.3. Vlasnik je 23. decembra 2026 prihvatio sve korake (*„Sve, kako je predloženo”*); upisani su u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) i [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md).

| Korak | Ideja | Izvor (platforma, godina) | Šta radi u Neo-u | Verzija | Srpski ili jugoslovenski ugao | Rad |
| --- | --- | --- | --- | --- | --- | --- |
| 1185 | **Režimi fokusa** (Rad, Učenje, Spavanje, Čitanje, Po meri) | OpenHarmony intelligentScene (API 23, 2026); HarmonyOS Ne uznemiravaj (2021); macOS Focus (2021) | Jedan prekidač u Brzom panelu (991) i u traci menija › Neo › *Fokus*; koristi server obaveštenja K4; lista dozvoljenih ljudi i programa; *ponovljen poziv u 15 min zvoni*; `FOCUS WORK\|STUDY\|SLEEP\|OFF` (`FOKUS RAD\|UCENJE\|SPAVANJE\|ISKLJUCI`) u Neo DOS-u | 1.0 | Režim *Učenje* za đake dok rade domaći, sa školskim zvonom kao gotovim ritmom (45 minuta rad, 5 odmor, veliki odmor); **prvi deo kodiran** (runda 13, 24. decembar 2026: `FOKUS`, REAL-PC-TEST 4ch) |
| 1186 | **Fokus koji se sam uključuje** | OpenHarmony scene (2026); HarmonyOS rasporedi (2021) | Pravila: po vremenu, po programu, po celom ekranu, kad se ekran deli ili snima; mala kartica kaže *Fokus Rad je uključen jer je Quill preko celog ekrana*; jedan klik za poništavanje; pravila u Prefs › Fokus | 1.1 | Gotov primer pravila *posle 22h tišina*, kao kućni red u beogradskoj zgradi | 1 č-m |
| 1187 | **Režim igre, automatski** | HarmonyOS NEXT režim igre (2025); Feral GameMode (Linux, 2018, BSD-3-Clause); Windows Game Mode (2017) | Kreće sa svakim programom sa police Igre, Arkadom, Steam-om u Linux kutiji ili programom preko celog ekrana u isključivom režimu; Ne uznemiravaj, efekti Isključeno, CPU profil Performanse, najviša GPU klasa, pauza poslova u pozadini, zaključan Win taster; sve se vraća kad igra završi; `GAMEMODE ON\|OFF\|AUTO` (`IGRA UKLJUCI\|ISKLJUCI\|AUTO`) | 1.0 | Prvi test naslovi: otvorene jugoslovenske i srpske igre u Arkadi (Galaksija programi kroz emulator), da se režim vidi na našem nasleđu; **prvi deo kodiran** (runda 13, 24. decembar 2026: `IGRA`, REAL-PC-TEST 4ch) |
| 1188 | **Traka za igru** (Win+G) | HarmonyOS traka za igru (2025); Xbox Game Bar (Windows 10, 2016) | Mala providna traka: snimak ekrana (898), snimanje (RECORD), brojač sličica, temperatura CPU-a i GPU-a, *Ne uznemiravaj*, *izađi iz režima igre*; nikad ne pokriva igru duže od sekunde | 1.1 | Natpisi ćirilicom ili latinicom kako je sistem podešen; crvena tačka Dijaninog šala svetli dok se snima | 1 č-m |
| 1189 | **Telefon kao džojped** | HarmonyOS NEXT nativno povezivanje (2024) | Telefon na istom Wi-Fi-ju otvori stranu ili vezu sa telefonom (729) i postane džojped za Arkadu; uparivanje kodom sa ekrana, bez naloga | 1.2 | Igra za dvoje u Arkadi, kao dva džojstika na Komodoru kod druga osamdesetih | 2 č-m |
| 1190 | **Panel Moji uređaji** (prevuci uređaj na ovaj PC) | HarmonyOS Super Device (HarmonyOS 3, 2022); Wild OS povezani uređaji (2026) | Panel pokazuje telefone, drugi PC i štampače u blizini; prevuci jedan na *Ovaj PC* da deliš clipboard, šalješ fajlove ili prikažeš ekran telefona; uparivanje kodom na LAN-u ili Bluetooth-u, **nikad onlajn nalog**; gradi se na 729-731 | 1.2 | Imena uređaja i panel potpuno na srpskom; reči za Bluetooth uparivanje proverava čovek koji govori srpski, ne mašinski prevod | 3 č-m |
| 1191 | **Nastavi na drugom uređaju** | HarmonyOS nastavak aplikacije (2021); Apple Handoff (2014) | Dokument u Quill-u, strana u Putniku / Voyager-u ili pesma u Gramofonu prelazi na drugi Neo PC jednim klikom, na istom mestu; samo između tvojih uparenih uređaja | 1.3 | — (bez posebnog ugla; imena fajlova sa č, ć, š, đ, ž ostaju cela pri prelasku) | 3 č-m |
| 1192 | **Biraš, ne daješ** (birač i dugmad jednim dodirom) | HarmonyOS NEXT System Picker i Security Controls (2024) | Program dobija samo fajl, sliku ili kontakt koji si izabrao u sistemskom biraču, nikad ceo folder; dugmad *Nalepi*, *Sačuvaj* i *Lokacija* u neo-ui.library daju pristup samo za taj dodir; proširuje karticu dozvola 359 i Sculpt korak *daj samo ovo* | 1.1 | Uklapa se u rad na eID-u i kvalifikovanom potpisu (715-722): program vidi samo dokument koji si izabrao da potpišeš | 2 č-m |
| 1193 | **„Šta može da dohvati” u Riznici** | Wild OS prodavnica (2026); Flathub dozvole (2018) | Pre instalacije svaki program pokaže kratku karticu običnim rečima: fajlovi, mreža, kamera, mikrofon, uređaji; crvena, žuta ili zelena linija po boji poverenja (359) | 1.0 | Obične srpske rečenice (*Može da čita tvoje slike*), ne tehnička imena; **prvi deo kodiran** (runda 13, 24. decembar 2026: `RIZNICA DOSEG`, REAL-PC-TEST 4ch) |
| 1194 | **Tačka vraćanja pre svakog ažuriranja** | Wild OS ažuriranja (2026); Windows System Restore (Windows ME, 2000) | INSTALL UPDATE uvek prvo napravi DeLorean snimak i pri sledećem startu ponudi *vrati nazad* ako se nešto pokvarilo; restart posle ažuriranja prvo pita | 1.0 | — (čuva vlasnikovo pravilo nadogradnje u mestu); **prvi deo kodiran** (runda 13, 24. decembar 2026: `TACKAPOVRATKA`, REAL-PC-TEST 4ch) |
| 1195 | **Strana „Umesto ovog Windows programa”** | Wild OS *Swap from Windows* (2026); AlternativeTo (2009) | Strana u Riznici: koristio si Paint, Word, Photoshop, Media Player, evo Neo programa ili programa iz Linux kutije i kako da počneš; bez Microsoft logotipa, samo imena | 1.0 | Kolona za programe uobičajene u srpskim školama i kancelarijama, i beleške o srpskoj ćirilici u fontovima; **prvi deo kodiran** (runda 13, 24. decembar 2026: `UMESTO`, REAL-PC-TEST 4ch) |
| 1196 | **Nov USB uređaj prvo pita** | Wild OS / Kicksecure (2026); USBGuard (Linux, 2015) | Nova tastatura ili mrežni uređaj koji se pojavi na USB-u pita *Dozvoliti ovaj uređaj?* (zaštita od BadUSB-a); diskovi i stikovi kojima već veruješ prolaze; podrazumevano uključeno u Fortress-u, opciono u Lite-u | 1.1 | — | 1 č-m |
| 1197 | **Jedan prozor, mnogo veličina ekrana** | OpenHarmony / ArkUI tačke prelaza (2021-2026); responzivni veb dizajn (2010) | Rasporedi u neo-ui.library sa tačkama prelaza, da jedan program stane na telefon, tablet, laptop i 4K radni sto; potrebno za Lite na telefonima (1.2) | 1.2 | Srpske reči su duže od engleskih: svaku tačku prelaza prvo testirati na srpskom | 3 č-m |
| 1198 | **Programi na pločici bez instalacije** | HarmonyOS atomic services i service widgets (2021) | Pločica može da otvori mali program iz Riznice bez pune instalacije i da ga ukloni kad završiš; samo lokalno, bez oblaka | 1.3 | Primer pločice: imendani i pravoslavni i katolički praznici za danas, red vožnje gradskog autobusa | 2 č-m |
| 1199 | **Jedan program preko zida ekrana** | WildOS (ex)situ, LRI / Inria, MIT, 2010-e **(treba proveriti: godina)** | Za plan video zida: Neo raširi jedan radni sto preko mnogo monitora, a telefoni i tableti u istoj sobi služe kao pokazivači i upravljači | 1.3 | Školska soba ili soba muzeja Galaksije: velika mapa jugoslovenskih računara na zidu, đaci pokazuju telefonima | 4 č-m |

Ukupno (usvojeno): 1.0 = 4,5 č-m (1185, 1187, 1193, 1194, 1195), 1.1 = 5 č-m (1186, 1188, 1192, 1196), 1.2 = 8 č-m (1189, 1190, 1197), 1.3 = 9 č-m (1191, 1198, 1199). Ukupno oko 26,5 č-m. Sledeći slobodan korak posle ove strane: **1200**.

## Šta Neo treba da izbegne

| Šta | Gde se vidi | Zašto ne |
| --- | --- | --- |
| Onlajn nalog za povezivanje uređaja | HarmonyOS Super Device traži isti HUAWEI ID | Neo nema naloge; uparivanje je kodom sa ekrana, LAN ili Bluetooth |
| AI asistent iz oblaka u režimima | Celia uključuje režim performansi za igre | Jedini asistent je offline Neo asistent (668-672); režimi rade i bez njega |
| Renderovanje igara u oblaku | HarmonyOS NEXT (2024) | Šalje tvoju igru na server kompanije; protivno pravilu „bez oblaka kompanije” |
| Izgled Windows 11-a | Wild OS | Neo ima svoje lice (Dijana, klasični Mac, BeOS, Amiga); kopiranje tuđeg izgleda je pravni rizik i rizik za identitet |
| Skrivena Windows virtuelna mašina | Wild OS Windows režim traži Windows 11 Pro, hardversku virtuelizaciju, 8 GB RAM-a, 30 GB | Neo zadržava dual boot (673) i Goste (357); Windows se nikad ne isporučuje |
| Obećavanje igara sa anti-cheat-om | Wild OS kaže da igre sa anti-cheat-om u kernelu ne rade | Reći to otvoreno u Riznici i u pomoći za režim igre |
| Uzimanje HarmonyOS NEXT koda | Zatvoren i vlasnički | Samo ideje, nikad kod, imena ni ikone |
| ArkTS / drugi model aplikacija | OpenHarmony Stage model | Neo programi ostaju Rust sa neo-ui.library; drugi model udvostručuje posao |

## Licence

| Projekat | Licenca | Šta znači za Neo (GPLv3) |
| --- | --- | --- |
| Wild OS | GPL-3.0-or-later (strana na SourceForge-u; javni GitHub je snimak privatne gradnje) | Ista porodica licenci kao Neo; kod bi mogao da se koristi uz credit, ali mi uzimamo samo ideje **(treba proveriti: fajl licence u repozitorijumu)** |
| WildOS (ex)situ) | MIT | Slobodno za ponovnu upotrebu uz napomenu o autorskim pravima |
| OpenHarmony | Apache-2.0 za najveći deo koda; kerneli imaju svoje (Linux GPL-2.0; LiteOS i ostali **treba proveriti**) | Apache-2.0 kod sme u GPLv3 program (čuvati NOTICE i credit), obrnuto ne; Apache patentna dozvola pomaže; imena *OpenHarmony* i logo kompatibilnosti nisu naši za upotrebu |
| HarmonyOS NEXT | Vlasnički, Huawei | Nikakva ponovna upotreba: samo ideje iz javnih opisa; *HarmonyOS*, *Celia*, *Super Device* su Huawei imena, Neo koristi svoja (*Moji uređaji*, *Igra*, *Fokus*) |
| Feral GameMode | BSD-3-Clause | Može da radi u Linux kutiji za Linux igre; Neo deo je naš kod |

## Izvori (pročitano 23. decembra 2026)

* Wild OS first look, StarryHope, 3. decembar 2026: https://www.starryhope.com/linux/wildos-first-look/
* Wild OS, LinuxLinks, novembar 2026: https://www.linuxlinks.com/wild-os-debian-based-linux-distribution/
* Wild OS na SourceForge-u: https://sourceforge.net/projects/wildos/
* Sajt Wild OS-a: https://wildos.io
* WildOS softver, ex)situ: https://ex-situ.lri.fr/software/wildos
* OpenHarmony, Wikipedia: https://en.wikipedia.org/wiki/OpenHarmony
* `@ohos.intelligentScene`, OpenHarmony dokumentacija: https://gitcode.com/openharmony/docs/blob/master/en/application-dev/reference/apis-basic-services-kit/js-apis-intelligentScene.md
* HarmonyOS Ne uznemiravaj, Huawei podrška: https://consumer.huawei.com/uk/support/content/en-gb15867488
* HarmonyOS Super Device, Huawei podrška: https://consumer.huawei.com/ca/support/content/en-us15982971
* HarmonyOS NEXT režim igre, Huawei Central, mart 2025: https://www.huaweicentral.com/harmonyos-next-5-0-0-130-public-beta-unlocks-a-new-game-mode/
* HarmonyOS režim performansi za igre, Huawei Central, jun 2025: https://www.huaweicentral.com/huawei-devices-getting-new-performance-mode-to-elevate-game-experience/
* HarmonyOS nativne igre, Huawei Central, jul 2024: https://www.huaweicentral.com/huawei-shares-harmonyos-native-game-features-and-enhancements/
* HarmonyOS NEXT System Picker i Security Controls, DEV Community: https://dev.to/xun_wang_6384a403f9817c2/harmonyos-next-new-paradigm-of-secure-access-analysis-of-system-picker-and-security-controls-5b97

Huawei Central i DEV Community su sekundarni izvori; ono što kažu označeno je „treba proveriti” gde je važno za korak.
