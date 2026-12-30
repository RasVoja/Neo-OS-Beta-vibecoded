# Zvuk i pokret za svaku temu: poslednji deo roadmapa

[English](THEME-SOUND-MOTION.md) · **Srpski** · Planirano 3. decembra 2026.

*Vlasnik je tražio (3. decembar 2026): „Neka dopune tema zvukom i animacijama (svih) idu na sam kraj roadmapa.” Zato su koraci **600 do 611** **poslednja stavka roadmapa** (stavka 40 u [PROGRESS.md](PROGRESS.md), poslednji red u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md)). Dolaze posle svih ostalih planiranih koraka, i posle koraka 590 do 597 ćirilične teme. Sve ovde je **[1.0]**, neobavezno, i bez novog programa: popunjava delove T6 (Zvuci) i T7 (Efekti) kompleta tema ([THEME-KIT.sr.md](THEME-KIT.sr.md)) za svaku temu.*

## Zavisnost: zvuk traži audio drajver

| Šta | Prvo treba | Danas |
| --- | --- | --- |
| **Animacije** (koraci 600 do 608) | Neo Kit i datoteka teme (222 do 224), komplet tema (1051 do 1053), profili efekata ([EYE-CANDY.sr.md](EYE-CANDY.sr.md)) | Mogu da rade na framebufferu, GPU klasa 0, bez drajvera |
| **Zvuci** (korak 609) | **Korak 146: audio drajver** (Intel HDA → ALSA → PipeWire, prvi deo Sonic Weapon-a) | **NBPOS nema audio drajver, i on sada nije u planu.** Korak 609 ostaje blokiran dok se ne uradi korak 146 |
| **Animacije koje prate muziku** (korak 610) | Korak 146, jezgro Sonic Weapon-a (331), skinovi tema i vizualizacije (384, 441) | Blokirano, kao korak 609 |

Dok audio drajver ne postoji, svaka animacija radi u tišini ili uz stalni ugrađeni ritam, pa na zvuk čekaju samo koraci 609 i 610.

## Pravila za svaku temu

- **Mirno podrazumevano.** Animacije prate profile efekata *Isključeno / Mirno / Puno / Po meri*. *Mirno* pokazuje samo male i spore; *Manje pokreta* i *Manje treptanja* gase sve; Win+Shift+F12 zaustavlja sve odjednom.
- **Zvuci isključeni ili tihi podrazumevano**, i uvek ispod sistemske jačine. Svi zvuci su naši snimci ili vlasnikovi instrumentali; bez semplova drugih sistema.
- **Ista funkcija u svakoj temi.** Animacija nikad ne krije procenat, dugme ili poruku.
- **Pull-down meni i ikona** (vlasnikovo pravilo): Neo meni › *Izgled* › *Zvuk i pokret* sa prekidačem po temi, i mala ikona note i talasa u prozoru Izgled. Neo DOS: `SETENV themesound on SAVE`, `SETENV thememotion calm SAVE`.

## Šta svaka tema dobija

| Tema | Animacije | Zvuci (posle koraka 146) | Inspirisano |
| --- | --- | --- | --- |
| **Jugonostalgija** | **Auto koji se gura** da upali: mali hečbek koji gura čovečuljak, zakašlje dimom i krene (zauzeti pokazivač i boot); **glasanje radničkog saveta**: ruke se dižu jedna po jedna kako se traka napretka puni, pa *„Usvojeno”*; **Galaksija palete**: Neo DOS prozor i pozadina smenjuju boje Galaksije, Orla, Pecoma i TIM-011 uz CRT treperenje | Klik klavirske dirke, kašalj i paljenje auta, čekić saveta, ton kraja programa | Galaksija (1983), Orao (1984), Pecom (1985), TIM-011 (1987); jugoslovenska svakodnevica 1980-ih |
| **„Ја волим Србију”** (ćirilična tema) | **Prase na ražnju** se okreće duž trake napretka i **sve više rumeni i zlati** kako procenat raste (jagnje ili *gibanica i proja* kad se izaberu); **Kolo**: krug malih igrača obilazi vizualizaciju i čuvar ekrana, brže pred kraj | Frula, kucanje na vrata, kratka truba na 100% | Seoske slave u Šumadiji; kolo (UNESCO lista, 2017) |
| **Roots (Korenje)** | **Gramofon na 33 i 45**: ploča ubrzava i usporava kad se promeni brzina, etiketa se malo njiše, ručica prilazi i diže se na pauzi, prašina u svetlu | Spuštanje igle, brujanje gramofona, dub eho na obaveštenjima, vlasnikovi instrumentali | Jamajčanski sound system-i (od 1950-ih); Technics SL-1200 (1972) |
| **Mesingana radionica** (steampunk) | Zupčanici se okreću u naslovnim trakama dok program radi, para pufne na otvaranju i zatvaranju, kazaljka manometra drhti pred 100%, džepni sat Clock kucka | Šištanje pare, kucanje, mali pisak na 100% | Steampunk (K. W. Jeter, 1987); Bebidžova diferencijalna mašina (1822) |
| **Retrofutura** (Anarho i retrofuturističke pozadine) | Linije skeniranja koje klize, kratak crveni glitch na otvaranju (bezbedan za fotosenzitivne), stranice zina koje se listaju na pozadini, linija *Piratski signal* | Kratak radio šum, zaustavljanje trake, pisaća mašina za zin | Sajberpank zinovi (1980-te); piratski radio (od 1960-ih) |
| **Neo srebrni** | **Platinasta lopta**: Boing lopta skakuće duž trake napretka i na boot ekranu; blag odsjaj pređe preko Trake jednom u minuti | Odskok lopte, blag zvon na startu | Boing Ball (Amiga, 1984); Mac OS 8 Platinum (1997) |
| **ICE Look** | QL stil: ICE 4 i ICE 8 palete bljesnu na startu, šrafure uklizaju ispod prozora, *Microdrive* traka se vrti dok radi | QL bip (naša kopija tona, ne sempl), zujanje Microdrive-a | Sinclair QL (1984); QL ICE (Eidersoft, 1985) |
| **Sve ostale teme** (Workbench, AmigaOS 4, Kristal, Prvi sto, Spectrum, Osternostalgie, GEM, Windows i Linux izgledi, konzolni izgledi i ostale) | Po jedan mali komplet animacija iz svog reda kompleta tema: traka napretka, zauzeti pokazivač, otvaranje i zatvaranje, vizualizacija uz stalni ritam | Po jedan komplet zvukova (start, obaveštenje, greška, Kanta) | Red svake teme u [THEME-KIT.sr.md](THEME-KIT.sr.md) |

Isto kao lista: Jugonostalgija dobija auto koji se gura, glasanje radničkog saveta i Galaksija palete; ćirilična tema dobija prase koje rumeni na ražnju i Kolo; Roots dobija Gramofon na 33 i 45; Mesingana radionica dobija zupčanike, paru i manometar; Retrofutura dobija linije skeniranja, glitch i stranice zina; Neo srebrni dobija Platinastu loptu koja skakuće; ICE Look dobija QL palete, šrafure i Microdrive; svaka ostala tema dobija jedan mali komplet iz svog reda. Zvuci za sve njih čekaju audio drajver (korak 146).

**Srpski aspekt:** dve od sedam imenovanih tema su naše (Jugonostalgija i ćirilična tema), a Kolo je i izbor čuvara ekrana u svakoj temi.

## Koraci 600 do 611 (sam kraj roadmapa)

| Korak | Posao | Oko |
| --- | --- | --- |
| 600 | Sloj animacija u kompletu tema: jedna vremenska linija po temi u datoteci teme, sličice crta Neo, poštuju se profili efekata i *Manje pokreta*, rezerva za GPU klasu 0 (manje sličica), meni *Zvuk i pokret* i njegova ikona | 0,5 č-m |
| 601 | Jugonostalgija: auto koji se gura, glasanje radničkog saveta, smena Galaksija paleta | 0,4 č-m |
| 602 | Ćirilična tema: prase koje rumeni na ražnju (sa izborima *Gozbe*), Kolo | 0,4 č-m |
| 603 | Roots: Gramofon na 33 i 45, promena brzine, ručica, prašina | 0,3 č-m |
| 604 | Mesingana radionica: zupčanici, para, kazaljka manometra, sat koji kucka | 0,3 č-m |
| 605 | Retrofutura: linije skeniranja, bezbedan glitch, stranice zina, Piratski signal | 0,3 č-m |
| 606 | Neo srebrni: Platinasta lopta koja skakuće, odsjaj Trake | 0,3 č-m |
| 607 | ICE Look: bljesak paleta, šrafure, Microdrive traka | 0,3 č-m |
| 608 | Po jedan komplet animacija za svaku ostalu temu, iz njenog reda kompleta tema | 2 č-m |
| 609 | **Kompleti zvukova za svaku temu** (deo T6), vlasnikovi instrumentali gde pristaju. **Treba korak 146, audio drajver** | 1,5 č-m |
| 610 | Animacije koje prate muziku: Kolo, Gramofon, zupčanici i vizualizacije igraju uz pravi ritam. **Trebaju koraci 146, 331, 384 i 441** | 1 č-m |
| 611 | Strane pomoći SR i EN, provera teme, HTML demo kartica i video (na prekretnici, pravilo rendera) | 0,3 č-m |

Oko **7,6 čovek-meseci**, još nije u proceni od 5 350 č-m. Sledeći slobodan korak posle ove strane: 612 (590 do 597 zauzima ćirilična tema).
