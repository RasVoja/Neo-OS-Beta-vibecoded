# Windows 11, moderni Linux i NBPOS: pošteno poređenje

*Dodato 30. novembra 2026. **Procena, ne test.** Brojke za Windows 11 i Linux su tipične vrednosti iz njihovih objavljenih zahteva i uobičajenog iskustva (treba proveriti na trenutnim stranama proizvođača); kolona NBPOS kaže šta postoji danas, a šta je samo plan.*

[English](COMPARISON.md)

Vlasnik je pitao kako cela Neo ideja danas stoji prema **Windows 11** (24H2/25H2) i **modernom Linux desktopu** (Ubuntu 24.04 LTS ili Fedora Workstation 41 i novija, GNOME). Ovo su kategorije u kojima NBPOS želi da se takmiči. Dve NBPOS kolone nas drže poštenim: **NBPOS danas** (kod u ovom repou, oko 0,84% procene za 1.0, testiran u QEMU-u i na jednom pravom PC-ju) i **1.0 cilj** (plan u [FEATURES.sr.md](FEATURES.sr.md), još nije stvaran).

Ocene: ●●●●● najbolji od tri · ●○○○○ najslabiji. Ocena za *1.0 cilj* je ono čemu težimo, pa je u *kurzivu*.

## Zbirna tabela

![Grafikon: Windows 11, moderni Linux, NBPOS danas i cilj 1.0 u osam kategorija, ocene 1 do 5 (procena)](img/comparison-sr.svg)


| Kategorija | Windows 11 | Moderni Linux (Ubuntu / Fedora) | NBPOS danas | NBPOS 1.0 cilj |
| --- | --- | --- | --- | --- |
| 1. Veličina i brzina instalacije | ●●○○○ | ●●●○○ | ●●●●● (sićušan, ali malo unutra) | *●●●●○* |
| 2. Intel/AMD i ARM | ●●●●○ | ●●●●● | ●●○○○ (ARM nije testiran) | *●●●●○* |
| 3. Lakoća korišćenja | ●●●○○ | ●●●○○ | ●○○○○ (samo prva radna površina) | *●●●●●* |
| 4. Kvalitet alata | ●●●●● | ●●●●○ | ●○○○○ | *●●●●○* (sa Linux kutijom) |
| 5. Odziv i korisnički doživljaj | ●●●○○ | ●●●●○ | ●●●●○ (mali, brz, ali malo toga radi) | *●●●●●* |
| 6. Lako održavanje i instalacija | ●●●○○ | ●●●●○ | ●●●○○ | *●●●●●* |
| 7. Edukativna i radna vrednost | ●●○○○ | ●●●●○ | ●●●○○ (čitljiv kod) | *●●●●●* |
| 8. Jedinstvene mogućnosti | ●●○○○ | ●●●○○ | ●●○○○ | *●●●●●* |

**U jednoj rečenici:** Windows 11 danas pobeđuje programima i podrškom za hardver, Linux otvorenošću i ARM-om, a NBPOS je mali, brz i čitljiv početak čije prave prednosti (mir, čitljivost, Amiga navike, jedan program po poslu) su još uglavnom na papiru.

## 1. Veličina i brzina instalacije (procena)

| | Windows 11 | Moderni Linux | NBPOS danas | NBPOS 1.0 cilj |
| --- | --- | --- | --- | --- |
| Preuzimanje | ISO oko 5,5 do 7 GB | ISO oko 2,5 do 6 GB | **ISO oko 17 MB** (gradnja od 29. novembra 2026) | oko 1,5 do 2,5 GB sa osnovom Linux kutije |
| Na disku posle instalacije | oko 25 do 40 GB; najmanji disk 64 GB | oko 8 do 15 GB; preporučeno 25 GB | radi sa ISO-a; par MB na disku | osnova oko 2 do 3 GB; programi Linux kutije posebno (Flatpak) |
| Vreme instalacije na SSD | oko 15 do 30 min plus ažuriranja i restarti | oko 8 do 20 min | još nema (živi ISO; instaler je plan, [INSTALLER.sr.md](INSTALLER.sr.md)) | ispod 10 min, jedan plan običnim rečenicama pre bilo kakvog upisa |
| Od starta do radne površine | oko 15 do 30 s | oko 10 do 25 s | par sekundi u QEMU-u (prva radna površina) | ispod 5 s na NVMe (cilj), procena 5 do 8 s na referentnom Zen 2 |
| Potreban nalog | Microsoft nalog u Home podešavanju (postoje zaobilaznice) | ne | ne | ne, nikad |

## 2. Kompatibilnost: Intel/AMD grana i ARM grana

| | Windows 11 | Moderni Linux | NBPOS danas | NBPOS 1.0 cilj |
| --- | --- | --- | --- | --- |
| x86_64 | vrlo široko, ali strog spisak procesora (zvanično Intel 8. gen, AMD Zen+ i noviji) i TPM 2.0 | vrlo široko, i stari PC-ji | QEMU, jedan pravi Threadripper PRO 3945WX sa Arc B580 (više ispravki iz njegovih izveštaja) | referenca Zen 2 i Intel 10. gen, stariji PC-ji sa isključenim efektima (Neo Revive) |
| ARM | Snapdragon laptopovi, emulacija x64 (Prism); bez Raspberry Pi-ja | odlično: Raspberry Pi, serveri, mnogo ploča | **samo QEMU `virt`; nije testirano na pravim pločama; otvoren je povremeni pad kernela** | Raspberry Pi 5 kao najmanja mašina |
| Drajveri | drajveri proizvođača za skoro sve | u kernelu za većinu hardvera; neki Wi-Fi i štampači teži | sopstveni mali drajveri (USB, NVMe, virtio, framebuffer) | Linux kao domen drajvera za ostalo (specifikacija, [FEATURES.sr.md](FEATURES.sr.md)) |

## 3. Lakoća korišćenja

- **Windows 11:** poznat većini ljudi; ali podešavanja su podeljena između Podešavanja i Kontrolne table, a sistem gura naloge, oblak i predloge.
- **Linux (GNOME):** čist i miran; neki poslovi se i dalje završavaju u terminalu, a svaka distribucija je malo drugačija.
- **NBPOS danas:** prva radna površina, Neo DOS i nekoliko malih programa; niko ga još ne treba koristiti za svakodnevni rad.
- **NBPOS cilj:** Lak i Pro režim, jedan program po poslu, pomoć koja zna odakle dolaziš, Dijana koja nikad ne prekida, isti tasteri svuda.

## 4. Kvalitet i upotrebljivost alata

- **Windows 11:** najširi izbor programa i igara; Office, Adobe i većina komercijalnog softvera.
- **Linux:** odlični slobodni alati (LibreOffice, GIMP, Kdenlive, Blender, Firefox), Steam sa Proton-om za mnoge igre; neki komercijalni alati fale.
- **NBPOS danas:** Neo DOS komande, Merač, Kalkulator, prvi alati za prozore; korisno za testiranje, ne za rad.
- **NBPOS cilj:** izvorni Neo programi za svakodnevne poslove (Ormar, Pero, Pismo, Album, Sonic Weapon) i **isti slobodni Linux programi** u Linux kutiji, sa Neo imenima koja kažu na čemu su zasnovani (jedinstvena mogućnost 11).

## 5. Odziv i korisnički doživljaj

- **Windows 11:** brz na novom hardveru; ažuriranja u pozadini, indeksiranje i telemetrija mogu da ga učine zauzetim; Start meni pokazuje predloge.
- **Linux:** obično lagan i brz; GNOME animacije glatke na modernoj grafici.
- **NBPOS danas:** vrlo mali i brz jer radi vrlo malo; prozor se pomera sa 60 slika u sekundi u QEMU-u.
- **NBPOS cilj:** pokazivač unutar jedne slike, programi za manje od 0,3 s na referentnom PC-ju, ništa u pozadini bez tvog da ([FEATURES.sr.md](FEATURES.sr.md) odeljak 4).

## 6. Lakoća održavanja i instaliranja programa

- **Windows 11:** Windows Update je automatski ali nametnut, sa restartima; programi iz Prodavnice, sa sajtova i iz winget-a, svaki se ažurira na svoj način.
- **Linux:** jedan menadžer paketa ažurira sve; Flatpak za desktop programe; retki kvarovi pri velikim nadogradnjama.
- **NBPOS danas:** živi ISO; još nema šta da se održava.
- **NBPOS cilj:** Grunch Obnova ažurira sistem kao celinu sa putem nazad, Vremeplov pokazuje prošlost pre nego što je vratiš, podešavanja kao verzije u `ENV:`, instaler koji može da poništi ono što je dodao.

## 7. Edukativna i radna vrednost

- **Windows 11:** dobar za učenje alata koje koristi većina kancelarija; sam sistem je zatvoren.
- **Linux:** odličan za učenje kako računari rade; sve je otvoreno, ali toga ima mnogo.
- **NBPOS danas:** mali Rust kernel i programi koje možeš da pročitaš za jedno popodne, dokumentovani na dva jezika; dobar za učenje kako OS startuje.
- **NBPOS cilj:** sistem kao udžbenik: čitljiv start, Neo DOS i Neo BASIC, Školska klupa i Dečja soba, strane *Ako dolaziš sa…*, svaka jedinstvena ideja kreditovana tamo odakle je došla.

## 8. Jedinstvene mogućnosti (akcenat)

Šta NBPOS planira, a ni Windows 11 ni uobičajeni Linux desktop nemaju odmah (ceo spisak sa „najbliže drugde" u [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md)):

- Amiga povlačenje ekrana na današnjim PC-jima ([done, prvi deo])
- Tri navike za restart odjednom: DOS, Amiga i RISC OS ([done])
- Uređivač starta sa cenom svakog reda
- Otvoreni prevod desnim klikom, bez mreže (klasa LibreTranslate, ne usluga u oblaku)
- Pametno spuštanje koje pokaže šta će uraditi pre nego što pustiš
- Vremeplov: vidi prošlost pre nego što se vratiš u nju
- Podešavanja kao verzije u `ENV:`
- Vidžeti kao ekran iza programa
- Neo Zen: veličina, vreme starta i memorija provereni pri svakoj promeni (korak 391)

## 9. Pristupačnost

Puno poređenje u [ACCESSIBILITY.sr.md](ACCESSIBILITY.sr.md). Ukratko: Windows 11 i macOS su danas ispred (zreli čitači ekrana, Brajev red, upravljanje glasom, godine testova); Neo je ispred po **jednom prekidaču za sve i nazad** (`ACCESS LARGE`), **tri načina** za svaku opciju, **starijim računarima** i **bez naloga**; isti kontrast u Neo DOS-u, meniju za start i svakom programu stiže sa koracima 1500 do 1503.

## Gde NBPOS nije dokazan

Rečeno jasno, da se gornja tabela ne čita kao obećanje:

- Urađeno je **0,84% procene za 1.0** (oko 7 160 sati od 5 350 čovek-meseci).
- Testiran samo u QEMU-u i na **jednom pravom PC-ju** (Threadripper PRO 3945WX, Arc B580).
- **ARM nije testiran** na pravom hardveru i ima otvoren povremeni pad kernela.
- Još nema instalera, Linux kutije, pregledača ni kancelarijskih programa.
- Sve brojke za 1.0 su inženjerske procene prema sličnim sistemima (Haiku, lagani Linux desktopi, Raspberry Pi OS), ne merenja.

**Četiri ograničenja koja Neo ne može da ukloni u 1.0** (broj programa, igre sa anti-cheat-om, najnoviji hardver od prvog dana, pregledač ravan Chrome-u) i kako ih slobodan softver smanjuje: [FAIR-LIMITS.sr.md](FAIR-LIMITS.sr.md).

Izvori za brojke za Windows i Linux (treba ponovo proveriti pre štampe): Microsoft, *Windows 11 specifications and system requirements*; Ubuntu, *Ubuntu Desktop system requirements*; Fedora, *Fedora Workstation hardware overview*.

**Šta dolazi u kutiji, alat po alat** (Neo 1.0, 1.1 i 1.2 naspram osnovne instalacije Windows 11, macOS 27 i Ubuntu 26.04, svaka tvrdnja sa izvorom): [IN-THE-BOX.sr.md](IN-THE-BOX.sr.md).

Vidi i: [NEO-ZEN.sr.md](NEO-ZEN.sr.md), [FEATURES.sr.md](FEATURES.sr.md) odeljak 4, [STATUS.sr.md](STATUS.sr.md).
