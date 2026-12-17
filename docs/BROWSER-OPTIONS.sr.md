# Pregledač: šta uzeti iz Opere, Vivaldija, Zena i Brave-a

Odluka vlasnika (12. decembar 2026). U roadmapu: koraci 700 do 703 (1.0) i 704 do 707 (1.1), vlasnik izabrao 12. decembra 2026.

Osnova: jedan Pregledač, WebKit prvi, Gecko drugi, Chromium treći (1.2). Podrazumevana pretraga Mojeek, DuckDuckGo NoAI brzi izbor, SearXNG dodatni, Google nikad. Sve opcije ispod rade na x86_64 prvo (ARM stub), [lite], i zavise od koraka 894 (osnova Putnika, prvi pregledač u 1.0) i koraka 251 (drugi motor).

## A. Privatnost

| # | Opcija | Inspired by (izvor, platforma, godina) | Verzija | č-m | Meni | Srpski ugao |
|---|---|---|---|---|---|---|
| P1 | **Štit po sajtu**: reklame, trackeri, kolačići trećih strana, skripte; broj blokiranih na dugmetu; izuzetak po sajtu | Brave Shields (Brave, 2019); uBlock Origin (Firefox/Chrome, 2014); Vivaldi blokator (2020) | 1.0 | 1,5 | Pregledač › Privatnost › Štit; Lock › Pregledač | regionalne filter liste za .rs sajtove (proveriti koje postoje) |
| P2 | **Odbij kolačić-banere sam** | Brave Cookie consent blocking (2023); Consent-O-Matic (Aarhus univ., 2019) | 1.0 | 0,5 | Privatnost › Baneri za kolačiće | prepoznaje "Prihvatam / Odbijam / Слажем се"; srpski ZZPL (2018) |
| P3 | **Čisti linkovi**: skida utm/fbclid, preskače redirect trackere i AMP | Brave debouncing i de-AMP (2021-2022); Firefox Query Parameter Stripping (2022) | 1.0 | 0,3 | Privatnost › Čisti linkovi; desni klik › Kopiraj čist link | |
| P4 | **Samo HTTPS** | HTTPS Everywhere (EFF, 2010); Firefox HTTPS-Only (2020); Brave (2021) | 1.0 | 0,2 | Privatnost › Samo HTTPS | |
| P5 | **Zaboravi ovaj sajt** kad zatvorim karticu | Brave Forgetful Browsing (2023) | 1.0 | 0,3 | desni klik na karticu › Zaboravi sajt | |
| P6 | **Zaštita od otiska prstiju** (nasumični canvas, audio, fontovi) | Brave farbling (2020); Tor Browser letterboxing (2019) | 1.1 | 1,5 | Privatnost › Otisak | |
| P7 | **Privatni prozor kroz Tor** (Tor iz Linux kutije) | Brave Private Window with Tor (2018); Tor Browser (2008) | 1.1 | 1 | Datoteka › Novi Tor prozor | |
| P8 | **Kontejneri**: odvojeni kolačići po namenama (posao, banka, igre), vezano za profile 1.1 | Firefox Multi-Account Containers (Mozilla, 2017); Zen Workspaces (2024) | 1.1 | 1 | Prikaz › Kontejner | |
| P9 | **Sinhronizacija bez oblaka kompanije**: šifrovano s kraja na kraj, samo između tvojih Neo računara (LAN, Hive) | Vivaldi Sync (2017); Firefox Sync (2007) | 1.1 | 1 | Podešavanja › Sinhronizacija | |
| P10 | **Odbrana na ulazu**: iskačući prozori, lažna obaveštenja, autoplay, preusmeravanja; offline liste zlonamernih i phishing sajtova; Karantin + ClamAV za preuzete fajlove; sandbox po kartici | Opera blokator iskačućih prozora (2000, proveriti); Gatekeeper (Mac OS X, 2007); ClamAV (2002); URLhaus (2018) | 1.1 (707) | 1,5 | Privatnost › Iskačući prozori, Karantin | prepoznaje lažne nagradne igre i "paket čeka" prevare na srpskom |
| P11 | **WireGuard VPN** u mrežnim podešavanjima, isključen po defaultu, ne u Pregledaču | WireGuard (Jason A. Donenfeld, 2015; Linux 5.6, 2020) | 1.1 (706) | 1,5 | Podešavanja › Mreža › VPN | dijaspora do svog Neo-a u Srbiji |

## B. Prilagođavanje

| # | Opcija | Inspired by (izvor, platforma, godina) | Verzija | č-m | Meni | Srpski ugao |
|---|---|---|---|---|---|---|
| C1 | **Brzo biranje** (pločice sajtova na novoj kartici) | Opera Speed Dial (Opera 9.2, 2007); Vivaldi (2016) | 1.0 | 0,3 | Prikaz › Brzo biranje | početni set: eUprava, RTS, Mojeek; nazivi ćir/lat |
| C2 | **Uspravne kartice i kompaktni režim** | Vivaldi (2016); Zen (2024); Edge (2021) | 1.0 | 0,5 | Prikaz › Kartice sa strane | |
| C3 | **Gomile kartica** (grupa u jednoj kartici) | Vivaldi Tab Stacks (2016) | 1.0 | 0,4 | desni klik › Složi u gomilu | |
| C4 | **Dve strane jedna pored druge** | Vivaldi Tab Tiling (2016); Zen Split View (2024); Haiku Stack & Tile (2010) | 1.0 | 0,5 | Prikaz › Podeli pogled | |
| C5 | **Radni prostori kartica = Neo Projekti** | Vivaldi Workspaces (2022); Zen Workspaces (2024); Lisa (1983) | 1.0 | 0,4 | Prozor › Projekat | |
| C6 | **Brze komande** (kucaš ime radnje, kartice, istorije) | Vivaldi Quick Commands (2016) | 1.0 | 0,4 | Win+K u Pregledaču | radi na srpskom i engleskom, ćir/lat |
| C7 | **Pokreti mišem** | Opera (Opera 5, 2001, proveriti godinu); Vivaldi (2016) | 1.0 | 0,3 | Podešavanja › Pokreti | |
| C8 | **Teme Pregledača prate Neo izgled**, po želji po dobu dana | Vivaldi Theme Schedule (2020); Zen Mods (2024) | 1.0 | 0,3 | Prikaz › Tema | Ja volim Srbiju i Jugonostalgija izgledi i u Pregledaču |
| C9 | **Uspavaj kartice + granice za RAM, CPU, mrežu** | Vivaldi Hibernate Tabs (2016); Opera GX GX Control (2019) | 1.0 | 0,5 | Kartica › Uspavaj; Domar prikazuje | |
| C10 | **Čitač** sa Čitaj naglas (SPEAK) | Safari Reader (Apple, 2010); Vivaldi Reader View (2016) | 1.0 | 0,3 | Prikaz › Čitač | Piper srpski glas |
| C11 | **Stranica ćirilicom ili latinicom** jednim klikom | Neo ideja; slični dodaci za Firefox postoje (proveriti ime i godinu) | 1.0 | 0,3 | Prikaz › Ćirilica/Latinica | čisto srpska funkcija |
| C12 | **Lanci komandi** (više radnji jednim tasterom) | Vivaldi Command Chains (2021); Amiga ARexx (1990) | 1.1 | 0,5 | Podešavanja › Lanci | |
| C13 | **Bočni panel** sa sajtovima i Neo programima (Beleške, Clips, Letter) | Vivaldi Web Panels (2015); Opera Sidebar (2017) | 1.1 | 0,6 | Prikaz › Bočni panel | |
| C14 | **Zaviri u link** bez nove kartice | Zen Glance (2024); Arc Peek (2023) | 1.1 | 0,3 | desni klik › Zaviri | |
| C15 | **Video iskače u svoj prozor** | Opera Video Pop-out (2016) | 1.1 | 0,3 | desni klik na video › Iskoči | |
| C16 | **Snimak cele strane** u Clips | Vivaldi Capture (2016) | 1.1 | 0,2 | Datoteka › Snimi celu stranu | |

## Zbir

| Verzija | Opcije | č-m |
|---|---|---|
| 1.0 (kraj roadmapa) | P1-P5, C1-C11 (16) | ~7,0 |
| 1.1 | P6-P11, C12-C16 (11) | ~9,4 |

## Ne uzimamo

| Šta | Zašto |
|---|---|
| Opera Aria, Brave Leo (AI) | nema AI iz oblaka kompanije; jedini asistent je Neo asistent u 1.2 |
| Brave Rewards, BAT, kripto novčanik | reklame i kripto nisu Neo |
| Opera besplatni "VPN", Opera Turbo | saobraćaj ide preko servera kompanije; umesto toga Tor (P7) i tvoj WireGuard (P11) |
| Brave Search kao podrazumevana | ima AI odgovore; ostaje Mojeek |
| Vivaldi pošta, kalendar, RSS u Pregledaču | to već rade Letter, Kalendar i News pločica (rastemo program, ne dupliramo) |

## Privatnost po Neo filozofiji (kratko)

- Sve što štiti je **uključeno od prvog dana**, bez naloga i bez oblaka kompanije.
- **Jedan prekidač po sajtu** (Štit), a Lock pokazuje sav saobraćaj Pregledača.
- Prečice sa **Win tasterom**: Win+Shift+N privatni prozor, Win+Shift+T Tor prozor (1.1), Win+Shift+Del zaboravi sajt, Win+K brze komande.
- **Nikad Google podrazumevano**, pretraga bez AI (Mojeek).
- Lozinke samo u **Keyring**-u, sinhronizacija samo između tvojih računara.
- Neo DOS: `BROWSER SHIELD`, `BROWSER FORGET <sajt>`.
