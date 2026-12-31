<p align="center"><img src="assets/logo/A-lockup-lat.svg" alt="Logo sistema Neo Boing Platinum OS: Dijana u platinastom pečatu" width="420"></p>

# Neo Boing Platinum OS

> **Lako za oko, lako za ruku, lako za rad, i prava zabava.**
>
> *Napred u prošlost.* · *Nadograđena nostalgija.*
>
> **Retro, ali spreman za budućnost.** (*Retro but future ready.*)

[English](README.md) · **Srpski**

**Zajednica:** [Telegram](https://t.me/neoboing) · [Reddit r/neoboing](https://www.reddit.com/r/neoboing/) · [Odysee](https://odysee.com/@RasVoja:f) · [GitHub](https://github.com/RasVoja/Neo-OS-Beta-vibecoded)

Neo Boing Platinum OS (NBPOS) je operativni sistem sa ljudskim licem: jedan sistem, isti za dete, odraslog i profesionalca. Treba da bude jedini računar u kući: pošta, veb, kancelarija, fotografije, muzika, učenje, igre i retro, bez naloga i bez telemetrije.

**Dijana**, stanar koji živi na radnoj površini, za sada je logo sistema. Pojavljuje se na stranama demoa i u video snimcima. Njeni crteži su u [assets/dijana/](assets/dijana/).

**Logo** je Dijana u platinastom pečatu sa plavom orbitom (varijante, ćirilična verzija i ekran pokretanja: [docs/LOGO.sr.md](docs/LOGO.sr.md)).

**Sistem stoji sam za sebe.** Njegovo prvo izdanje, **Neo Boing Platinum OS**, pravi se za obične računare koji postoje danas: opšte **x86_64 PC računare** i **ARM ploče**. Nikakav poseban hardver nije potreban. Odvojeni *konceptni računar* (konceptni hardver) ukratko je opisan na kraju ove strane kao opciona ideja za budućnost; nije potreban da bi se sistem gradio, pokretao ili koristio.

> **Stanje: kod je ovde i otvoren za doprinose.** Jezgro *Tvrđava* (Fortress) podiže se na x86_64 i AArch64 u QEMU-u i sa pokretačkog ISO-a (BIOS i UEFI). Pokreće programe pisane u Rustu u korisničkom režimu, sa ovlašćenjima (capabilities) i portovima za poruke, i ima tastaturu (US i srpska latinica), miša (PS/2 i USB), ekran sa prozorima, disk, terminal i Neo DOS komandnu liniju. Prvi Neo program radi i na Genode-u sa seL4 (vidi [genode/](genode/README.sr.md)). U [docs/STATUS.sr.md](docs/STATUS.sr.md) se prati šta je urađeno i planirano; [docs/FEATURES.sr.md](docs/FEATURES.sr.md) navodi sve mogućnosti po obimu; [docs/PROGRESS.md](docs/PROGRESS.md) je dnevnik razvoja korak po korak (na engleskom).
>
> **Napredak (25. decembar 2026):** urađeno je oko **5 %** procene za 1.0 (oko 268 od 5 350 čovek-meseci, 60 rundi kodiranja), uz test ISO S-180. Šta sada radi, po oblastima: [ROADMAP-1.0.sr.md, *Gde smo*](docs/ROADMAP-1.0.sr.md#gde-smo). Sledeći cilj: 10 %.

> **O imenu.** Do 18. novembra 2026. sistem se zvao *NeoOS* (ili *Neo OS*). To ime koriste i drugi, nepovezani projekti, pa se sada zove **Neo Boing Platinum OS**. *Boing* je ovde pozdrav duhu Amige; projekat ne koristi logo Amiga Boing Ball, koji je zaštitni znak svog vlasnika. Neka imena programa u kodu još pokazuju staro ime. Video snimci su prepravljeni na novo ime 27. novembra 2026. (vidi [docs/VIDEOS.sr.md](docs/VIDEOS.sr.md)).

## Korisničko uputstvo i pomoć

| | Srpski | English |
| --- | --- | --- |
| **Korisnički vodič (počni ovde)**: sve strane planova i mogućnosti kao veb stranice | [guide/html-sr/index.html](guide/html-sr/index.html) | [guide/html-en/index.html](guide/html-en/index.html) |
| Isti vodič kao jedan PDF | [NBPOS-vodic-sr.pdf](guide/NBPOS-vodic-sr.pdf) | [NBPOS-guide-en.pdf](guide/NBPOS-guide-en.pdf) |
| Beta priručnik radne površine (u izradi) | [neo-prirucnik-beta.html](docs/html/sr/neo-prirucnik-beta.html) | [neo-manual-beta.html](docs/html/en/neo-manual-beta.html) |
| Za ljubitelje AmigaOS-a, klasičnog Mac OS-a, RISC OS-a, BeOS-a i Haiku-a: šta sistem pozajmljuje od svakog (stranica, PDF od 2 strane, video 0:58) | [neo-klasici.html](docs/html/sr/neo-klasici.html) · [PDF](guide/NBPOS-klasici-sr.pdf) · [video](docs/video/sr/NBPOS-klasici-sr.mp4) | [neo-classics.html](docs/html/en/neo-classics.html) · [PDF](guide/NBPOS-classics-en.pdf) · [video](docs/video/en/NBPOS-classics-en.mp4) |
| Piši, pošalji, pričaj: Pero u tri režima, Pismo (pošta) i Razgovor (čet bez naloga), plan sa demoom i videom 0:47 | [strana](docs/WRITE-SEND-TALK.sr.md) · [demo](docs/html/sr/demo/neo-pisi-posalji-pricaj.html) · [video](docs/video/sr/NBPOS-pisi-posalji-pricaj-sr.mp4) | [page](docs/WRITE-SEND-TALK.md) · [demo](docs/html/en/demo/neo-write-send-talk.html) · [video](docs/video/en/NBPOS-write-send-talk-en.mp4) |
| Zadaci, temperatura i Mapa: plan sa demoom i videom 0:40 | [zadaci](docs/TASKS.sr.md) · [mapa](docs/MAP.sr.md) · [demo](docs/html/sr/demo/neo-zadaci-mapa.html) · [video](docs/video/sr/NBPOS-zadaci-mapa-sr.mp4) | [tasks](docs/TASKS.md) · [map](docs/MAP.md) · [demo](docs/html/en/demo/neo-tasks-map.html) · [video](docs/video/en/NBPOS-tasks-map-en.mp4) |
| Iz MorphOS-a: sedam malih radosti, plan sa demoom i videom 0:36 | [strana](docs/MORPHOS.sr.md) · [demo](docs/html/sr/demo/neo-morphos.html) · [video](docs/video/sr/NBPOS-iz-morphos-a-sr.mp4) | [page](docs/MORPHOS.md) · [demo](docs/html/en/demo/neo-morphos.html) · [video](docs/video/en/NBPOS-from-morphos-en.mp4) |
| Iz Atarija, p.OS-a, Amithlona i Amiga Anywhere-a: GEM pogodnosti, Atari kutija u Arkadi, režim Strana u Peru, MIDI od prvog minuta, pospremanje posle programa, klasična sesija iz menija za pokretanje, Neo Anywhere programi (plan, koraci 345 do 354) | [Atari strana](docs/ATARI.sr.md) · [MorphOS strana, nov deo](docs/MORPHOS.sr.md) | [Atari page](docs/ATARI.md) · [MorphOS page, new part](docs/MORPHOS.md) |
| Instaler, drajveri i jedan kit: plan sa demoom i videom 0:45 | [instaler](docs/INSTALLER.sr.md) · [kit](docs/LOOK-AND-KIT.sr.md) · [demo](docs/html/sr/demo/neo-instaler.html) · [video](docs/video/sr/NBPOS-instaler-kit-sr.mp4) | [installer](docs/INSTALLER.md) · [kit](docs/LOOK-AND-KIT.md) · [demo](docs/html/en/demo/neo-installer.html) · [video](docs/video/en/NBPOS-installer-kit-en.mp4) |
| Napredne funkcije: meni pri pokretanju, Uređivač pokretanja, Stack & Tile, jedna skripta za svaki program i još, plan sa demoom i videom 0:47 | [strana](docs/ADVANCED.sr.md) · [demo](docs/html/sr/demo/neo-napredno.html) · [video](docs/video/sr/NBPOS-napredno-sr.mp4) | [page](docs/ADVANCED.md) · [demo](docs/html/en/demo/neo-advanced.html) · [video](docs/video/en/NBPOS-advanced-en.mp4) |
| Kako će pomoć raditi u sistemu (F1, slike pravog ekrana, bez mreže) | [docs/HELP.sr.md](docs/HELP.sr.md) | [docs/HELP.md](docs/HELP.md) |
| Pravljenje pokretačke slike i prvo paljenje na PC-ju | [docs/BUILD-ISO.sr.md](docs/BUILD-ISO.sr.md) | [docs/BUILD-ISO.md](docs/BUILD-ISO.md) |
| Proba na pravom računaru i izveštaj o tome šta se desilo | [docs/REAL-PC-TEST.sr.md](docs/REAL-PC-TEST.sr.md) | [docs/REAL-PC-TEST.md](docs/REAL-PC-TEST.md) |

GitHub prikazuje HTML kao izvorni kod. Preuzmi repozitorijum kao ZIP (ili samo fasciklu `guide/`) i otvori `index.html` u pregledaču; ne trebaju ni server ni mreža. `python3 scripts/build-guide.py` ponovo gradi vodič (HTML i PDF) iz Markdown fajlova u `docs/`.

## Neo Boing Platinum OS: na čemu radi

Neo Boing Platinum OS je jedan sistem koji se gradi i testira sada, a funkcije su podeljene po verzijama 1.0, 1.1, 1.2, 1.3 i kasnije. Preuzima sve iz ranije pune i Pro verzije što softver može na današnjem hardveru, uključujući igre, kreativne i muzičke programe, Ormar Pro, Zgusni, Pločice i sistem pomoći. Izdanje podešeno za Neo hardver bilo bi samo optimizovana podverzija istog OS-a, ne posebno izdanje.

- **Opšti x86_64 PC**: prvi razvojni cilj, sa PC-jem na AMD Zen 2 (Ryzen 3000) kao referencom i Intel Core 10. generacije kao ekvivalentom. Radi u QEMU-u i sa USB-a ili CD-a (hibridni ISO, BIOS i UEFI).
- **Opšti ARM (AArch64)**: sada QEMU `virt`, zatim **Raspberry Pi 5** (glavna ARM ploča; i Pi 4).
- **Neo Revive**: sistem sa USB-a na starim 64-bitnim UEFI računarima (otprilike od 2012, 2 GB RAM-a ili više).
- **Telefoni**: eksperimentalno, samo gde postoje otvoreni drajveri.

Programi koji već postoje za Linux (igre, Kdenlive, GIMP, gThumb, qBittorrent, Hydrogen i drugi) rade u **Linux kutiji** preko Flatpaka, pod Neo imenima i sa Neo pravilima privatnosti, dok ne nastanu izvorne verzije. Vidi [docs/FEATURES.sr.md](docs/FEATURES.sr.md), [docs/GAMES.sr.md](docs/GAMES.sr.md), [docs/CREATIVE-APPS.sr.md](docs/CREATIVE-APPS.sr.md) i [docs/MUSIC.sr.md](docs/MUSIC.sr.md).

### Sistemski zahtevi: Minimum, Optimalno, Maksimum (procena)

*Leti na svakoj klasi.* Cela tabela, tri generacije klasa, ARM, zvuk i automatsko prepoznavanje nivoa su u [docs/REQUIREMENTS.sr.md](docs/REQUIREMENTS.sr.md).

| | **Minimum** | **Optimalno** | **Maksimum** |
| --- | --- | --- | --- |
| Procesor | Athlon 64 X2 ili Core 2 (2005–2006), samo 64-bitni | AMD Zen 2 ili Intel Core 10. gen. | Threadripper klasa ili vrhunski Intel Core 10. gen. (referenca: Threadripper PRO 3945WX) |
| Memorija | 4 GB | 16 GB | 64 GB (referenca), 128 GB+ za težak video |
| Najbrže skladište klase | SATA II SSD, Ultra320 SCSI; IDE/PATA radi | NVMe PCIe 4.0 (Zen 2), PCIe 3.0 (Intel 10. gen.) | NVMe PCIe 4.0, više diskova |
| Grafika | OpenGL 2.1 | Vulkan, ili bar OpenGL 3.3 | Najnoviji Vulkan koji drajver nudi (referenca: Intel Arc B580) |
| Zvuk | Nivo Sound Blaster 16 | Nivo AWE32 (wavetable, SoundFont) | Nivo AWE64 / EAX / 5.1, malo kašnjenje klase ASIO |
| ARM (neprovereno) | Raspberry Pi 3/4 | Raspberry Pi 5 | Najjači ARM sa otvorenim drajverima |

Imena Sound Blaster kartica su mera onoga što čujete, preko zvučnog sloja Sonic Weapon na bilo kom savremenom čipu; stare ISA kartice se samo emuliraju u Arkadi. NBPOS pri svakom paljenju pronalazi svoj nivo i sam se podešava (pregazi se u Podešavanja › Ovaj računar › Nivo, ili komandom `LEVEL` u Neo DOS-u).

### Šta očekivati na današnjem hardveru (procena)

Ciljevi za planiranu radnu površinu 1.0, još ne merenja; cela tabela i napomene su u [docs/FEATURES.sr.md](docs/FEATURES.sr.md#4-performanse-na-današnjem-hardveru-procena).

| | **Raspberry Pi 5**, 8 GB (optimalni ARM) | **Intel Core 10. gen.** (npr. i5-10400), 16 GB | **AMD Zen 2** (npr. Ryzen 5 3600 sa grafičkom karticom), 16 GB (referenca) |
| --- | --- | --- | --- |
| Od paljenja do stola | oko 10–15 s sa SSD-a | oko 5–8 s | oko 5–8 s |
| Glatka radna površina na 60 Hz | 1080p, svi efekti | 1440p, svi efekti | 4K, svi efekti |
| Otvorenih prozora pre nego što išta uspori | oko 15–20 | oko 40 | 50 i više |
| Programi iz Linux kutije | kancelarija, veb, GIMP; Kdenlive 1080p uz proxy fajlove | svi; Kdenlive 4K uz proxy fajlove | svi; Kdenlive 4K |
| Igre i Arkada | 2D igre, SuperTuxKart na niskim; emulatori do PlayStation 1 | 3D igre na srednjim; do Nintendo 64 i Dreamcast | 3D igre na visokim; do PlayStation 2 i GameCube |

**Otvoreni prevod [1.0].** Desni klik na bilo koji dokument, veb stranu ili označen tekst, pa *Prevedi na…*, i dobijate ga na nekom od velikih svetskih jezika. Koristi **LibreTranslate** sa modelima Argos Translate, na vašem računaru i bez mreže kad su jezički paketi preuzeti; ništa ne ide u Google Translate ni u drugi servis u oblaku. Vidi [docs/FEATURES.sr.md](docs/FEATURES.sr.md).

**Ugrađeni mrežni servisi i podaci [1.0].** U duhu Amiga tipova podataka, mreža je još jedna stvar koju sistem poznaje: prikaz veba kao sistemska usluga (WebKit), FTP, SFTP, SMB i WebDAV serveri kao imenovane ikone diskova na stolu, Flash kroz Ruffle, `.jar` programi kroz OpenJDK, SMB i NFS za kućni NAS, Syncthing i veza sa telefonom bez oblaka i SQLite ugrađen za svaki program. Pokreću se samo drajveri koji tvom hardveru trebaju. Vidi [docs/NETWORK-DATA.sr.md](docs/NETWORK-DATA.sr.md) i listu dokazanih ideja od 1982. do danas u [docs/UNIQUE-FEATURES.sr.md](docs/UNIQUE-FEATURES.sr.md#dokazane-ideje-od-1982-do-danas).

## Demoi sistema

Simulacije u pregledaču koje pokazuju mogućnosti samog sistema. Prave se da pokažu kakav će sistem biti; nisu sam sistem. Preuzmi fasciklu i otvori fajl u pregledaču.

| | Srpski | English |
| --- | --- | --- |
| Svi demoi (počni ovde) | [neo-demoi.html](docs/html/sr/demo/neo-demoi.html) | [neo-demos.html](docs/html/en/demo/neo-demos.html) |
| Neo sto | [neo-demo.html](docs/html/sr/demo/neo-demo.html) | [neo-demo.html](docs/html/en/demo/neo-demo.html) |
| Ormar Pro i Dvojac (menadžer fajlova) | [neo-ormar.html](docs/html/sr/demo/neo-ormar.html) | [neo-cabinet.html](docs/html/en/demo/neo-cabinet.html) |
| Ormar Pro: Magelan (pravila i automatizacija) | [neo-ormar-magellan.html](docs/html/sr/demo/neo-ormar-magellan.html) | [neo-cabinet-magellan.html](docs/html/en/demo/neo-cabinet-magellan.html) |
| Neo DOS (komandna linija) | [neo-dos.html](docs/html/sr/demo/neo-dos.html) | [neo-dos.html](docs/html/en/demo/neo-dos.html) |
| Pločice i Traka | [neo-ploce.html](docs/html/sr/demo/neo-ploce.html) | [neo-tiles.html](docs/html/en/demo/neo-tiles.html) |
| Zgusni (kompresija i arhive) | [neo-zgusni.html](docs/html/sr/demo/neo-zgusni.html) | [neo-crunch.html](docs/html/en/demo/neo-crunch.html) |
| Piši, pošalji, pričaj: Pero u tri režima, Pismo i Razgovor (plan, još nije kodirano) | [neo-pisi-posalji-pricaj.html](docs/html/sr/demo/neo-pisi-posalji-pricaj.html) | [neo-write-send-talk.html](docs/html/en/demo/neo-write-send-talk.html) |
| Prvi Sto (retro tema) | [neo-prvi-sto.html](docs/html/sr/demo/neo-prvi-sto.html) | [neo-first-desk.html](docs/html/en/demo/neo-first-desk.html) |
| Škola, jezici, vesti, veza sa telefonom, i Neo asistent (otvoreni model na tvom računaru, verzija 1.2) | [docs/html/sr/demo](docs/html/sr/demo) | [docs/html/en/demo](docs/html/en/demo) |
| Dijana, stanar (pixel i vektorski crteži) | [assets/dijana/](assets/dijana/) | [assets/dijana/](assets/dijana/) |

## Slogani

Lajtmotiv (zvanični od 29. novembra 2026): **Lako za oko, lako za ruku, lako za rad, i prava zabava.**

> **Svaka ideja ima svoje mesto, u pravo vreme i sa pravim alatom.**

> **Uči sa tobom, ne umesto tebe.** (Mozak, [docs/BRAIN.sr.md](docs/BRAIN.sr.md))

- *Samo otvori kutiju s alatom i radi.*
- *Najbolji fajlovi su tvoji: da ih gledaš, koristiš i praviš.*
- *Majstor za sve.* (jedan sistem za poštu, školu, video, muziku, igre i retro)
- *Leti na svakoj klasi.* (od Athlona 64 X2 do Threadrippera, [docs/REQUIREMENTS.sr.md](docs/REQUIREMENTS.sr.md))

- *OS od ljudi, za ljude.* (uz platinastu lopticu)
- *Nismo iz svemira, ali naš OS jeste.* (omaž Planu 9)
- *Tvoj računar. Tvoja pravila. Nijedna planeta nije bezbedna.* (Plan 9 sreće Rat svetova)
- *Prošlost u osnovi, budućnost u pogledu.*
- *Pada, odskače, nikad se ne ruši.* (platinasta loptica)
- *Ponekad se vrate: tvoji fajlovi, iz Kante.* (omaž Stivenu Kingu)
- *Marsovci dolaze? Neka, imamo rezervnu kopiju.*
- *Bez panike. To je samo operativni sistem.* (Daglas Adams)
- *Napred u prošlost.* · *Nadograđena nostalgija.* · *Premotaj. Razvij. Ubrzaj.* (podcelina Retrofutura, [docs/RETROFUTURE.sr.md](docs/RETROFUTURE.sr.md))
- **Retro, ali spreman za budućnost.** · *Retro but future ready.* (usvojeno 16. decembra 2026: izgled i navike klasika na osnovi koja koristi najnovije čipove kad ih ima, a radi i bez njih; plan za napredni hardver: [docs/FUTURE-READY.sr.md](docs/FUTURE-READY.sr.md))
- **Sve najbolje od otvorenog softvera, sa novim idejama.** · *The best of open source, with new ideas.* Kratko: *Otvoren motor, Neo srce.* · *Open engine, Neo heart.* (usvojeno 23. decembra 2026: isporučujemo najbolje slobodne programe sa Neo licem, Neo vezama i novim idejama, a popravke vraćamo; [docs/FLOSS-APPS-PROPOSAL.sr.md](docs/FLOSS-APPS-PROPOSAL.sr.md))

### Tri parole za promociju

Vlasnik ih je usvojio 17. decembra 2026. Idu zajedno, ovim redom, u objavama, brošuri, videima i demo stranama; moto ostaje red ispod naslova.

| # | Tema | Srpski | English |
| --- | --- | --- | --- |
| 1 | Izgled | **Retro izgled, lokalni mozak.** | **Retro look, local brain.** |
| 2 | Asistent | **Asistent radi na tvom računaru. Offline.** | **Your assistant runs on your PC. Offline.** |
| 3 | Cela slika | **Retro, ali spreman za budućnost.** (moto, gore) | **Retro but future ready.** |

- *Lokalni mozak* je Mozak ([docs/BRAIN.sr.md](docs/BRAIN.sr.md)): uči na tvom računaru i ništa ne šalje van uređaja.
- *Asistent* je Neo asistent, otvoreni model koji radi offline na tvom računaru. Planiran je za verziju 1.2, pa se do tada parola koristi uz „stiže u 1.2“. U proizvodu nema AI iz oblaka nijedne kompanije.

### Tri načina za svaki posao

Vlasnik ju je usvojio 18. decembra 2026, uz tri parole iznad (one ostaju kakve jesu).

| | Srpski | English |
| --- | --- | --- |
| Parola | **3 načina za svaki posao.** | **3 ways to do things.** |
| Puna izjava | **3 načina za svaki posao: grafikom, DOS komandama i u programskom jeziku BASIC.** | **3 ways to do things: with graphics, with DOS commands, and in the BASIC programming language.** |
| Šala (samo u planu promocije, ne u imenu ni logu) | *Više je puteva do cilja.* | *More ways to compute a cat, instead of skinning it.* |

- Tri načina su **Neo DOS, radni sto (GUI) i Neo BASIC**. Pravilo (vlasnik, 18. decembar 2026): sve u sistemu je dostupno iz sva tri, a svaka nova mogućnost OS-a dodaje se u sva tri.

Šale u samom sistemu, rečenice dana, haiku, Šašavi mod i ime za tvoj računar su u [docs/EASTER-EGGS.sr.md](docs/EASTER-EGGS.sr.md).

### OS koji raste sa tobom

Vlasnik ju je usvojio 18. decembra 2026, uz tri parole za promociju i tri načina za svaki posao (oni ostaju kakvi jesu).

| | Srpski | English |
| --- | --- | --- |
| Parola | **OS koji raste sa tobom.** | **An OS that grows with you.** |

- Raste sa **tobom**: dečji, običan i pro profil (verzija 1.1), svaki sa svojim podešavanjima i dokumentima; Mozak uči tvoje navike na tvom računaru ([docs/BRAIN.sr.md](docs/BRAIN.sr.md)); programi dobijaju nove režime umesto da se menjaju novim aplikacijama.
- Raste sa **tvojim računarom**: isti sistem od Raspberry Pi 5 ili starijeg PC-ja do radne stanice, a noviji hardver koristi kad ga ima (*Retro, ali spreman za budućnost*).

### Lako na vrhu, snaga ispod

Vlasnik ju je usvojio 23. decembra 2026. kao pravilo za svaku funkciju od sada (*„Ease of use, power is beneath”*).

| | Srpski | English |
| --- | --- | --- |
| Parola | **Lako na vrhu, snaga ispod.** | **Easy on top, power underneath.** |
| Duže | **Lako za svakoga na prvi pogled. Sva snaga klik dublje.** | **Easy for everyone at first sight. All the power one click deeper.** |

- **Na vrhu**: svaka funkcija ima jedan jednostavan ulaz: tri izgleda za izbor, jedno dugme *Popravi računar*, jedno polje za pretragu, rezervna kopija koja je sama uključena, jedan tih savet Mozga, igre i videi koji počinju odmah, tri do pet izbora na strani Prefs-a.
- **Ispod**, nad istim podacima: Theme Central, Prva pomoć, filteri pretrage i Pametne fioke, svako podešavanje rezervne kopije, svako pravilo Mozga čitljivo i izmenljivo, NeoFilm Pro, *Prikaži stručne opcije*, svako podešavanje kao tekst fajl u `ENVARC:`, Neo DOS i Neo BASIC.
- Ništa se ne pretvara i ne gubi kad odeš dublje i vratiš se. Koraci 1211 do 1217 u [docs/ROADMAP-1.0.sr.md](docs/ROADMAP-1.0.sr.md#verzije-10-i-11-lako-na-vrhu-snaga-ispod-koraci-1211-do-1217); kako to pokazuju pomoć i tutorijali: [docs/HELP.sr.md](docs/HELP.sr.md#lako-na-vrhu-snaga-ispod).

## Pristupačnost: Neo se prilagođava tebi

**Krupno slovo, jak kontrast, jedan prekidač.** Pregled, pošteno poređenje i parole za promo: **[docs/ACCESSIBILITY.sr.md](docs/ACCESSIBILITY.sr.md)**.

| Danas (kodirano) | Prvo u sledećoj rundi | Zatim |
|---|---|---|
| `ACCESS LARGE ON` čini sve krupnim, OFF vraća tvoja podešavanja; visok kontrast, sto 100 do 300 %, pokazivač 1x do 3x, lepljivi tasteri, titlovi, krupnije slovo u Neo DOS-u | krupno slovo i kontrast u svakom programu (1500), **belo na crnom** (1501), **crn pokazivač sa belom ivicom** (1502), lupa Win+plus (1503) | čitač ekrana Orca, spori tasteri i miš sa tastature, podešavanja miša, palete za daltoniste, tastatura na ekranu, test sa stvarnim korisnicima (1.0); Brajev red (1.1) |

Gde je Neo ispred: jedan prekidač za sve i nazad; isto na stolu, u Neo DOS-u i (posle 1501) u meniju za start; tri načina za svaku opciju; radi na starijim računarima; bez naloga, bez oblaka.

## Pregledač

Program koji se najčešće otvara dobija svoj pregled: **[docs/BROWSER.sr.md](docs/BROWSER.sr.md)**. Parole: *Kraj ratova pregledača* (*End of Web Wars*) · *Mirno pregledanje, tvoja pravila.*

| Verzija | Šta Pregledač dobija |
|---|---|
| 1.0 | WebKit sa drugim motorom po kartici kad stranica ne radi; privatnost od prvog dana (Štit po sajtu, kolačić-baneri, čisti linkovi, samo HTTPS, Zaboravi sajt); kartice sa strane, dve stranice jedna pored druge, Brzo biranje, Win+K, Čitač sa čitanjem naglas, stranica ćirilicom ili latinicom (koraci 251, 700-703) |
| 1.1 | Zaštita od otiska pregledača, Tor prozor, kontejneri, sinhronizacija samo između tvojih računara, WireGuard VPN, odbrana od iskačućih prozora i phishing-a, Karantin za preuzimanja; bočni panel, Zaviri, video u svom prozoru (koraci 704-707) |
| 1.2 | Tri motora: WebKit, pa Gecko, pa Chromium kao poslednja rezerva; *Sakrij AI kutije na stranicama*; Pitaj Neo pretražuje sa linkovima ka izvorima kad dozvoliš (korak 671) |

Podrazumevana pretraga bez AI odgovora (Mojeek, DuckDuckGo NoAI, SearXNG), nikad Google kao podrazumevani, bez AI kompanija u Pregledaču.

## Fer ograničenja

Gde Neo ne može da pobedi u 1.0, rečeno otvoreno, i kako slobodan softver smanjuje svako ograničenje. **Šta je poznato da danas ne radi i šta nikad ne može da radi: [docs/WHAT-DOES-NOT-WORK.sr.md](docs/WHAT-DOES-NOT-WORK.sr.md).** Slobodni putevi za svako ograničenje: [docs/FAIR-LIMITS.sr.md](docs/FAIR-LIMITS.sr.md); prijave iz sistema, spisak i prioritet popravki su koraci 1761 do 1783.

| Ograničenje u 1.0 | Šta ga smanjuje |
| --- | --- |
| Broj programa | Linux kutija sa Flatpak-om, Wine za Windows programe, Android soba (1.1), veb programi u Putniku, strana *Umesto* |
| Igre sa anti-cheat-om | Proton kroz Steam (1.2), otvorene mrežne igre; Windows na drugom disku za igre čiji proizvođači blokiraju Linux |
| Najnoviji hardver od prvog dana | Linux domen drajvera, Mesa i Vulkan, ažuriranje firmvera, siguran osnovni ekran |
| Pregledač ravan Chrome-u | WebKit sa drugim motorom po kartici, Firefox iz Linux kutije; Chromium samo kao poslednja rezerva |

> **Fer ograničenja.** Neo je mlad sistem i veći deo 1.0 je još u planu; ono što danas ne radi navedeno je prvo, u [Šta ne radi](docs/WHAT-DOES-NOT-WORK.sr.md). U 1.0 je planirano da Linux kutija pokreće slobodne Linux programe, ali neće svaki Windows program raditi. Igre čiji proizvođači blokiraju anti-cheat na Linuxu traže Windows, koji Neo boot meni pokreće jednim tasterom. Najnovijem hardveru može da zatreba ažuriranje pre nego što proradi do kraja. Putnik je planiran na WebKit-u, sa drugim motorom za sajtove kojima treba. Planirano je da svaki program i uređaj ima oznaku: Radi, Radi uz napomenu, Ne radi ili Neprovereno.

## Video snimci sistema

Dva kratka videa samog sistema, oba sa pravim snimcima ekrana iz QEMU-a. Prvi pokazuje paljenje preko BIOS-a i UEFI-ja, prvi prozor, Neo DOS, srpsku latinicu i šta je u planu za 1.0. Drugi pokazuje šta je novo: Dijanu na Traci, njen savet posle greške i laku noć pri gašenju, pločicu Merač i posao ispod haube (bez treperenja, USB iza razdelnika, USB i PCI u Neo DOS-u). Konceptni hardver se ne pojavljuje ni u jednom.

| | Srpski | English |
| --- | --- | --- |
| Neo Boing Platinum OS: sistem (1:16, 720p) | [NBPOS-sistem-sr.mp4](docs/video/sr/NBPOS-sistem-sr.mp4) | [NBPOS-system-en.mp4](docs/video/en/NBPOS-system-en.mp4) |
| Šta je novo u sistemu (0:46, 720p) | [NBPOS-sta-je-novo-sr.mp4](docs/video/sr/NBPOS-sta-je-novo-sr.mp4) | [NBPOS-whats-new-en.mp4](docs/video/en/NBPOS-whats-new-en.mp4) |

Konceptni računar ima svoj video, u odeljku o konceptu na kraju ove strane. [docs/VIDEOS.sr.md](docs/VIDEOS.sr.md) navodi sve snimke i kojoj strani koji pripada.

## Dokumenti o sistemu

| Dokument | Srpski | English |
| --- | --- | --- |
| Neo Boing Platinum OS 1.0: specifikacija i plan razvoja (njena poglavlja o hardveru su konceptni hardver) | [PDF](docs/pdf/sr/Neo-Boing-Platinum-OS-1.0-specifikacija.pdf) · [veb](docs/html/sr/neoos-1-0.html) | [PDF](docs/pdf/en/Neo-Boing-Platinum-OS-1.0-specification.pdf) · [veb](docs/html/en/neoos-1-0-specification.html) |
| Šta Neo još ume | [PDF](docs/pdf/sr/Neo-sta-jos-ume.pdf) | [PDF](docs/pdf/en/Neo-what-else-it-can-do.pdf) |
| Dosadilo vam je? (šta sistem uklanja iz svakodnevnog rada) | [PDF](docs/pdf/sr/Neo-dosadilo-vam-je.pdf) | [PDF](docs/pdf/en/Neo-fed-up.pdf) |

Specifikacija je radni nacrt. Sve brojke u njoj su inženjerske procene, a ne merenja.

## Arhitektura u jednoj tabeli

| Sloj | Šta je |
| --- | --- |
| Aplikacije i igre | Menadžer fajlova, pregledač, kancelarija, Arkada (MAME, DOSBox, ScummVM, RetroArch), programi iz kataloga Riznica, Linux programi u Linux kutiji |
| Neo Kit i Lux | Jedan alat za prozore, teme, Datatipovi, port za skripte u svakoj aplikaciji |
| Sistemski servisi | Exec-N (portovi za poruke), Dispečer, Hronos (snimci stanja), Obnova (A/B ažuriranja), Brava (privatnost), Vremeplov (rezervne kopije), Nađi |
| Drajveri | Izvorni drajveri u Rustu; kod Linux drajvera samo u izolovanim komponentama |
| Tvrđava | Mikrojezgro klase seL4 koje deli memoriju, procesorsko vreme i ovlašćenja |
| Pokretanje i Sef | Pokretač (danas GRUB ili UEFI), potpisana A/B slika sistema, ključevi |

Pravila dizajna: odziv pre propusnosti; jedan sistem, jedan API, jedan izgled; svaka aplikacija se može skriptovati; malo i razumljivo, sa budžetom veličine i memorije za svaku sistemsku aplikaciju. Sistem se piše u Rustu.

Izgled radne površine, *Neo Srebro*, prati klasični Mac OS uz najbolje iz BeOS-a, Haiku-a, MorphOS-a i Amige. Svako ime, ikona i crtež su delo projekta. Srpski (latinica i ćirilica) i engleski (UK i US) su prvi jezici, a komplet za lokalizaciju olakšava dodavanje bilo kog drugog jezika.

## Piši, pošalji, pričaj

> *Napiši jednom. Pošalji kao mejl, PDF, e-knjigu, ili kao živi fajl prijatelju.*

**Pero** piše običan tekst, Markdown ili HTML, na jedno dugme razmaka, i izvozi u HTML, PDF i EPUB. **Pismo** šalje isti dokument kao pravi HTML mejl sa slikama, a **Razgovor** ga šalje drugom Neo korisniku na mreži, bez naloga, kao živi fajl koji oboje menjate. Inspirisano Dreamweaver-om, MetalWeb-om i RocketCake-om, YAM-om na Amigi i Irisom na MorphOS-u, i WookieChat-om. Plan i koraci kodiranja: [docs/WRITE-SEND-TALK.sr.md](docs/WRITE-SEND-TALK.sr.md).

**Mapa** drži celu zemlju na tvom disku: rute peške, biciklom i kolima sa isključenom mrežom, a svaka adresa koju napišeš u Peru, Pismu ili Razgovoru je mesto na jedan klik. Inspirisano OpenStreetMap-om, Organic Maps-om i Amiga tipovima podataka: [docs/MAP.sr.md](docs/MAP.sr.md). A Traka tiho pokazuje koliko je računar topao; klik pokaže koji zadatak to radi ([docs/TASKS.sr.md](docs/TASKS.sr.md)).

**Iz MorphOS-a**, sedam malih radosti: ISO montiran desnim klikom, traka putanje u Ormaru Pro, meniji na dugmićima prozora, istorija ostave na Traci, Amiga emulacija u prozoru, čarobnjak za Amigu u Arkadi u jednom koraku, i ceo disk kao jedan fajl za rezervne kopije ([docs/MORPHOS.sr.md](docs/MORPHOS.sr.md)).

**Iz Atarija: snaga za narod.** Uz izglede GEM, MiNT i Štamparski sto: *Pokreni sa parametrima*, funkcijski taster po programu, živ ikonizovan prozor, otvoren drag and drop protokol, Atari kutija u Arkadi sa slobodnim EmuTOS-om, režim Strana u Peru u duhu Calamusa sa Štamparskom sobom, i MIDI od prvog minuta. Iz p.OS-a, Amithlona i Amiga Anywhere-a: pospremanje posle programa, klasična sesija pravo iz menija za pokretanje i mali Neo Anywhere programi u WebAssembly-ju ([docs/ATARI.sr.md](docs/ATARI.sr.md), [docs/MORPHOS.sr.md](docs/MORPHOS.sr.md)).

**Jedan izgled, jedan kit:** svaki Neo program koristi iste kontrole, ikone, obaveštenja i jedan fajl teme, kao što su MUI i MagicWB radili za Amigu ([docs/LOOK-AND-KIT.sr.md](docs/LOOK-AND-KIT.sr.md)). **Sa štapića na disk:** grafički Instaler koji nacrta tvoje diskove, nikad ne dira Windows, ceo plan kaže običnim rečenicama i može da ga vrati, plus pregled hardvera koji nudi prave drajvere sa izvorom i licencom ([docs/INSTALLER.sr.md](docs/INSTALLER.sr.md)). Instalera još nema; ovo je plan.

**Još dublje:** drži Esc pri pokretanju za meni sa *Pokreni kao poslednji put kad je radilo*; vidi i menjaj celo pokretanje sistema u Uređivaču pokretanja, sa sekundama koje svaki red košta; slepi prozore sa Stack & Tile; pusti da jedna skripta upravlja svakim otvorenim programom, kao ARexx; štampaj na bilo kom mrežnom štampaču bez drajvera; montiraj Raspberry Pi kao disk `PI:` ([docs/ADVANCED.sr.md](docs/ADVANCED.sr.md)). Plan, još nije kodirano; AxRT je za 2.0.

**Neo DOS odrasta:** pun AmigaDOS `ASSIGN` (`ADD`, `DEFER`, `PATH`), šabloni `NAREDBA ?`, šabloni `#?`, `ASK` sa `IF WARN`, `CHARSETCONVERT` za stare srpske kodne strane, i iz MorphOS-a `MOUNT SSH:`, `MIRROR`, `AUTOMATE`, `NTP`, `PING` i `TRACE` ([docs/NEO-DOS.sr.md](docs/NEO-DOS.sr.md)). Sve skrivene naredbe su u **Skrivenoj škrinji** ([docs/EASTER-EGGS.sr.md](docs/EASTER-EGGS.sr.md)).

**Više u svakom programu, ne više programa:** jedan Pregledač sa dva web motora, Arkada koja sama bira ScummVM ili FinalBurn Neo, režim pikselske umetnosti u NeoPhoto-u, dugme Produkcija u Gramofonu, kartica Metlar u Domaru, tabele u DreamCatcher-u i *Zaključaj ovaj folder* u Bravi ([docs/MORE-IN-EACH.sr.md](docs/MORE-IN-EACH.sr.md)).

**Neo BASIC raste, i izgled QL-a:** najbolje iz SuperBASIC-a sa Sinclair QL-a sa Toolkit II, NextBASIC-a sa ZX Spectrum Next-a i BASIC-a 65 sa MEGA65 ulazi u Neo BASIC: procedure i petlje sa imenom, `WHEN ERRor`, fajlovi i zadaci iz Toolkit II, sprajtovi, `PLAY`, podeljeni uređivač i taster za zamrzavanje. Izborna tema **ICE Look** donosi QL-ove boje papira i mastila i četvrtaste prozore, a **SymbOS Look** kompaktan sto u stilu Windows-a 95 po SymbOS-u sa Amstrad CPC-a; probaj oba u [demou tema](docs/html/sr/demo/neo-teme.html) ([docs/NEO-BASIC.sr.md](docs/NEO-BASIC.sr.md), [docs/THEMES.sr.md](docs/THEMES.sr.md)). Iz **OS-9** (Microware, 1979): moduli provereni pre učitavanja, deljeni moduli, imenovani deljeni podaci i grupe zadataka ([docs/ADVANCED.sr.md](docs/ADVANCED.sr.md), koraci 270 do 273).

**Neo BASIC u Hollywood stilu, i vizuelno kodiranje:** ideje iz Hollywooda, multimedijalnog jezika za Amigu (Airsoft Softwair, 2002): slike i zvuci kao imenovani objekti, slojevi koji se sami iscrtavaju, prelazi jednom reči, događaji umesto vrtenja u petlji, jedan fajl za isporuku i program koji nikad ne može da sruši sistem. Isti program može da se sklopi i od blokova, kao dijagram toka ili na pozornici, a DreamCatcher mapa uma postaje Neo BASIC program i nazad ([docs/NEO-BASIC.sr.md](docs/NEO-BASIC.sr.md), odeljci 9 do 11; koraci 510 do 518).

**Još šest izgleda:** MorphOS **Ambient**, klasičan Amiga **Workbench** (sa AROS varijantom), **AmigaOS 4** sa Reaction gedžetima, crno-zlatni **Zlatni ormarić** po Neo Geo-u, lak **GEOS** izgled za male računare, i napredan **Spectrum** izgled sa 15 boja, atributskim ćelijama, menijem 128 i Spectrum Next režimom. Svaki je jedan fajl teme, svaki sa zaslugama ([docs/THEMES.sr.md](docs/THEMES.sr.md), koraci 304 do 309).

**Još devet izgleda za Windows, Linux i Atari korisnike:** **Siva kancelarija** po Windows NT 4.0 i 2000, **Staklo** sa elementima Viste i 7, **Retro prozor** nižeg prioriteta za ljubitelje 3.1 do ME, **Čisto sivo** po MATE-u, **Meki dok** po Zorin OS-u i Ubuntu-u, **Inje** po Deepin-u, Atari **GEM Look** i **MiNT Look**, i **Štamparski sto** za DTP po Calamus-u. Svaki je jedan fajl teme, svaki sa zaslugama ([docs/THEMES.sr.md](docs/THEMES.sr.md), koraci 316 do 324).

**Konzolni izgledi i skinovi Arkade, sa poštovanjem:** **Lila kontroler** po Super Nintendu, **Turbo crna** po Sega Master System-u i Mega Drive-u (režimi 8 i 16 bita) i **Noćna mačka** po Atari Jaguar-u pridružuju se **Zlatnom ormariću** (Neo Geo). Arkadna sala dobija svoje skinove, koji se biraju odvojeno od teme sistema, i **Srebrni daljinski** (CDTV) i **Plavi disk** (CD32), a ceo sistem uči da prepoznaje konzolne igre. Uzimaju se samo paleta, raspored i osećaj, sa Neo imenima i bez logotipa, fontova i zvukova; PlayStation izgleda nema ([docs/THEMES.sr.md](docs/THEMES.sr.md), [docs/GAMES.sr.md](docs/GAMES.sr.md), koraci 376 do 381).

**Retrofutura: Mesingana radionica i Anarho (opcioni izgledi):** steampunk izgled u mesingu, bakru i drvetu sa manometrima kao trakama napretka i mesinganim Vremeplovom, i crveno-crni sajberpank izgled sa šablon-pismom i pozadinama-zinovima. Oba stavljaju deljenje među ljudima u prvi plan: **Dodaj dalje** (LocalSend, šifre od tri reči po uzoru na Magic Wormhole, Syncthing folderi, metapodaci se prvo uklone), **Biblioteka** u Listaju (The Anarchist Library, Project Gutenberg, Standard Ebooks, Wikizvornik EN i SR; samo veze i katalozi), **Trezor** (šifrovani folder), **Košnica** (razmena preko Bluetooth-a i Wi-Fi Direct-a bez interneta) i **Stanica** (lokalni strim za zajednicu). Svaka tema od sada može da da skinove sistemskim programima i jednu svoju vizuelizaciju Gramofonu. Bez Tor-a, bez dark weba, bez Anarchist Cookbook-a. Slogani: *Napred u prošlost* · *Nadograđena nostalgija*, ispisuju se i dok se sistem diže. Svaka tema dobija ceo **komplet teme** (skinovi, vizuelizacija, pokazivač, zvuci, Dijanin kostim…), a Neo DOS klasične anarhističke šale (`BAKUNIN`, `MAKHNO`, `KROPOTKIN`…). Vidi [docs/RETROFUTURE.sr.md](docs/RETROFUTURE.sr.md) i [docs/THEME-KIT.sr.md](docs/THEME-KIT.sr.md).

**Osternostalgie, ka zvezdama!** Neobavezan izgled po računarima istočne Evrope (Robotron, Z80 klon U880, KC 85), Sputnjiku i optici planetarijuma Carl Zeiss: dečji svemirski plakati bojicama, Neo DOS u KC režimu, traka napretka *petogodišnjeg plana* i **Drug Robi**, koji odgovara *„Da, druže!”*. Retro izgled, ne politička poruka ([docs/OSTERNOSTALGIE.sr.md](docs/OSTERNOSTALGIE.sr.md), koraci 412 do 418, nizak prioritet).

**Jugonostalgija, samoupravno, a radi!** Neobavezan izgled po jugoslovenskim kućnim računarima (Galaksija, Lola 8, TIM-011, Pecom, Orao) i svakodnevici 1980-ih: prozori od furnira, Neo DOS u režimu Galaksija, mali auto koji se gura da upali, samoupravna traka napretka, TV kontrolna slika i **nesvrstani prozor** koji se smešta u sredinu, uz sve jezike bivše Jugoslavije napred. Topla uspomena, ne politička poruka ([docs/YUGONOSTALGIA.sr.md](docs/YUGONOSTALGIA.sr.md), koraci 580 do 586, nizak prioritet).

**Grafika, stariji računari i diskovi:** **Neo RTG**, jedan grafički sloj iznad svake kartice po uzoru na Amiga RTG (CyberGraphX, Picasso96), čita šta kartica i monitor umeju, čuva 800 x 600, 1024 x 768 i 1920 x 1080 kao rezerve, bira najviše osvežavanje, a profili Efficient, Pro i HDR zasive ono što kartica ne može. *Prilagođava se mogućnostima kartice i uvek daje najbolju, najsvetliju i najoštriju sliku.* **Neo for Retro PC** donosi sistem na rane x86_64, Core 2 i starije ARM ploče. **Nativni Neo fajl sistem** nema swap, ima malo fragmentacije, žurnal i dinamički keš diska, čuva sistemski deo zaštićenim a tvoj deo na prvom mestu; NBPOS čita i piše FAT32, exFAT, ext3/4, NTFS i Amiga OFS/FFS i SFS, a novi fajl sistem je jedan modul ([docs/GRAPHICS.sr.md](docs/GRAPHICS.sr.md), [docs/FILESYSTEM.sr.md](docs/FILESYSTEM.sr.md), koraci 333 do 344).

**Tvoj deo računara, bolje čuvan:** sistem je potpisan sloj samo za čitanje, pa su zaista tvoji samo dokumenti i podešavanja. Svaki program sada čuva podešavanja u svom `ENV:` folderu sa deset verzija unazad, Vremeplov ih prvo bekapuje, a ažuriranje ih nikad ne dira (po AmigaOS `ENV:`/`ENVARC:` i NixOS generacijama). Novo u planu je i: `>NIL:`, `PIPE:`, `TCP:` i `SPEAK` u Neo DOS-u, Obnova sa jednim dugmetom *Ažuriraj* po MorphOS Grunch-u, AutoTune za tvoj procesor, čuvari ekrana iz Skrivene škrinje, vidžet vesti sa redom za čitanje bez interneta, pravila ICE Look-a u tamnoj i kontrastnoj temi i borbena vožnja Potjera ([docs/ADVANCED.sr.md](docs/ADVANCED.sr.md), [docs/NEO-DOS.sr.md](docs/NEO-DOS.sr.md), koraci 274 do 285).

**Vremeplov, lako čuvanje podataka, put kroz vreme:** rezervne kopije i vraćanje nacrtani kao naš retro-futuristički auto koji vozi u budućnost dok pravi kopiju i pretvara se u viktorijansku vremensku mašinu (po H. Dž. Velsu, 1895) kad vraća. U planu se zvao DeLorean; to ime se ne koristi jer je zaštićen znak. Jedan fajl koji svaki sistem može da otvori čuva tvoja podešavanja, dokumente i Sto, nikad sistem; vraćanje pokaže datum i pregled prošlosti, pita dva puta i čuva povratnu kartu. Raste i pomoć: jedna pretraga za ceo OS, tutorijal pri prvom paljenju i strane *Ako prelazite sa…* za Windows, Mac, Linux, Amigu i 8-bitne klasike; pokazivač koji se uvek vidi, u tri veličine; brza promena jezika pored sata. Plan: koraci 361 do 374 ([docs/BACKUP.sr.md](docs/BACKUP.sr.md), [docs/HELP.sr.md](docs/HELP.sr.md)).

**Korenje, Rasta i Reggae izgled (opciono):** crvena, zlatna i zelena pruga na vinil crnoj, gramofon u Gramofonu, Dijana sa naočarima, čuvar ekrana *Dub talasi* i Neo DOS egg-ovi `ONELOVE`, `ROOTS`, `DUB`, `SKANK` i `IRIE`. Nikad podrazumevano. Zvuci su naši i vlasnikovi; tema Legalizuj je kutak 18+ sa linkom ka kompilaciji, samo za naloge odraslih ([docs/RASTA-THEME.sr.md](docs/RASTA-THEME.sr.md), koraci 382 do 388).

## Učenje sa Neom

> ***OS sa kojim učiš praveći.***

Pomoć koja uči dok radiš, kratka pomoć u svakom programu i pisano uputstvo (1.0), puna uputstva (1.1) i interaktivni tutorijali u programima (1.2). Za zajedničko učenje ne treba nalog ni oblak: **Razgovor**, **DreamCatcher** table, **Pero zajedno** i **Školska klupa** rade na kućnoj ili školskoj mreži, pa rad dece ostaje u učionici. Već u sistemu (decembar 2026): Pomoć za ceo sistem sa *Nije pomoglo*, F1 u programima, obilazak pri prvom startu, Pero sa izvozom u HTML, EPUB i PDF, veći ekran i red čitača. Plan po verzijama, sa scenarijom videa i time kako se uklapaju chat, zajednički rad i deljenje fajlova: [docs/LEARNING.sr.md](docs/LEARNING.sr.md). Gde piše *Plan*, još nije kodirano.

## Mozak

> ***Uči sa tobom, ne umesto tebe.***

**Mozak** pamti i povezuje tvoje projekte, ljude, fajlove i ono što već znaš, na tvom računaru, bez naloga i bez oblaka. Pokaže ti kako se radi sve do klika, posao uradi tek kad potvrdiš njegov plan, i uči te lestvicom pomoći (nagoveštaj, objašnjenje, primer, rešenje) umesto da deli gotove odgovore. *Šta znam o tebi* pokazuje sve što pamti, sa dugmetom **Zaboravi ovo** na svakoj stavci. Pamćenje i pravila stižu u 1.1 bez AI modela; slobodan govor u 1.2 samo preko Neo asistenta, otvorenog modela na tvom računaru. Nijedan model iz oblaka neke kompanije nije ugrađen. Plan: [docs/BRAIN.sr.md](docs/BRAIN.sr.md).

## Planovi i liste mogućnosti

| Strana | Šta pokriva |
| --- | --- |
| [docs/FEATURES.sr.md](docs/FEATURES.sr.md) | Sve što sistem radi ili planira, sa oznakama [gotovo], [u izradi], [1.0] ili [koncept] |
| [docs/STATUS.sr.md](docs/STATUS.sr.md) | Etape i napredak |
| [docs/ROADMAP-1.0.sr.md](docs/ROADMAP-1.0.sr.md), [docs/ROADMAP-1.3.sr.md](docs/ROADMAP-1.3.sr.md) | Svaki korak po prioritetu za 1.0, 1.1 i 1.2, i plan za 1.3; sledeći slobodan broj koraka **1344** (24. decembar 2026) |
| [docs/ADDITIONS-MAPPING.sr.md](docs/ADDITIONS-MAPPING.sr.md) | Novo 23. decembra 2026: koje opisane funkcije su imale korak, a koje nisu; sada imaju korake **1001 do 1039** i **1059 do 1065** (BeOS i RISC OS ideje), a četiri sudara brojeva su pomerena na **1040 do 1058** (Retrofutura, Neo ASIO, komplet teme, Intelligent Crunch) |
| [docs/WHAT-DOES-NOT-WORK.sr.md](docs/WHAT-DOES-NOT-WORK.sr.md) | Šta danas ne radi, šta nikad ne može da radi i zašto, šta čeka upstream, kako prijaviti; 31. decembar 2026 |
| [docs/FAIR-LIMITS.sr.md](docs/FAIR-LIMITS.sr.md) | Fer ograničenja 1.0 (programi, igre sa anti-cheat-om, najnoviji hardver, pregledač), slobodni putevi koji ih smanjuju, pet poštenih oznaka, tekst za promo; koraci 1761 do 1783, 31. decembar 2026 |
| [docs/BROWSER.sr.md](docs/BROWSER.sr.md) | Pregledač u 1.0, 1.1 i 1.2 na jednoj strani: motori, pretraga bez AI, privatnost, parole, scenario videa; dodato 12. decembra 2026 |
| [docs/FUTURE-READY.sr.md](docs/FUTURE-READY.sr.md) | *Retro, ali spreman za budućnost*: moto i napredni hardver (3D GUI, lokalni Neural API, Mozak na tihom čipu, sistemski offload, instrukcije po poslu) uz pravilo da sve radi i bez njega; koraci 832 do 840 (u roadmapu); dodato 16. decembra 2026 |
| [docs/GAMES.sr.md](docs/GAMES.sr.md) | Igre u 1.0 i kasnije: naše igre, Arkada (MAME, DOSBox, ScummVM, RetroArch) i igre otvorenog koda preko Flatpaka |
| [docs/CREATIVE-APPS.sr.md](docs/CREATIVE-APPS.sr.md) | NeoFilm (Kdenlive), NeoPhoto (GIMP i Inkscape), Album (gThumb); NeoFilm za profesionalni video (FFV1 original, ProRes ili DNxHR proksi, AV1 za objavu, hardversko kodiranje, *Konvertuj u…* desnim klikom), dodato 29. novembra 2026 |
| [docs/MUSIC.sr.md](docs/MUSIC.sr.md) | HippoPlayer, qBittorrent, Hydrogen, beatmaker, razmena sa trekerom, CD plejer, zvučni sistem Sonic Weapon |
| [docs/WIDGETS.sr.md](docs/WIDGETS.sr.md) | Vidžet režim za svaki program, muzički vidžet, medijski tasteri i glasovne komande |
| [docs/APP-NAMES.sr.md](docs/APP-NAMES.sr.md) | Jednostavna imena programa i na čemu je koji zasnovan |
| [docs/KIDS.sr.md](docs/KIDS.sr.md) | Neo Boing Platinum OS za decu |
| [docs/RAD.sr.md](docs/RAD.sr.md) | RAD: u osnovnoj verziji |
| [docs/AMIGA.sr.md](docs/AMIGA.sr.md), [docs/CLASSIC-MAC.sr.md](docs/CLASSIC-MAC.sr.md), [docs/MORPHOS.sr.md](docs/MORPHOS.sr.md), [docs/ATARI.sr.md](docs/ATARI.sr.md), [docs/BEOS-HAIKU.sr.md](docs/BEOS-HAIKU.sr.md), [docs/RISC-OS.sr.md](docs/RISC-OS.sr.md), [docs/SYSTEM7-REFERENCE.sr.md](docs/SYSTEM7-REFERENCE.sr.md) | Ideje i programi preuzeti iz drugih sistema |
| [docs/RESIDENTS.sr.md](docs/RESIDENTS.sr.md), [docs/MASCOT.sr.md](docs/MASCOT.sr.md) | Stanari: Dijana, plus Prasence mangulica, Mačka i Šimpanza za izbor u meniju |
| [docs/DREAMCATCHER.sr.md](docs/DREAMCATCHER.sr.md), [docs/TOGETHER.sr.md](docs/TOGETHER.sr.md), [docs/EVERYDAY-APPS.sr.md](docs/EVERYDAY-APPS.sr.md), [docs/PLAN9.sr.md](docs/PLAN9.sr.md) | Novo 28. novembra 2026: **DreamCatcher** („Svaka ideja ima svoje mesto”: mapa uma, beleške, zadaci), **Kanal** (YouTube bez reklama, FreeTube), Sastanak (Jitsi), Emisija (OBS), DJ pult (Mixxx), Školska klupa, Vreme, Kolekcija, VideoCraft; **Pametno spuštanje**; odeljci o pristupačnosti i generaciji Z u [UNIQUE-FEATURES](docs/UNIQUE-FEATURES.sr.md); omaž **Planu 9** (Neo Razvodnik, `p9fs`, imenski prostori); **Školsko zvono**, omaž ZX Spectrumu |
| [docs/MODERN-OS.sr.md](docs/MODERN-OS.sr.md) | Novo 29. novembra 2026: istražena **moderna konkurencija** (FlowOS, HexOS, AnyVM, Friend OS i „Anywhere OS”, Redox, Theseus, Fuchsia, Qubes OS, NixOS) i šta NBPOS uzima: **Prozor u moj Neo** (tvoj sto u pregledaču), **Kućni server** sa Kopijom kod druga, **Gosti** (drugi slobodni sistemi jednim klikom), **Čuvar sistema**, **Neo recept**, **Boje poverenja**, **kartica dozvola**, živi titlovi i pokazivač glavom; koraci 355 do 360 |
| [docs/WRITE-SEND-TALK.sr.md](docs/WRITE-SEND-TALK.sr.md) | Novo 28. novembra 2026: **piši, pošalji, pričaj**. Pero u tri režima (običan tekst, Markdown, HTML) sa izvozom u HTML, PDF i EPUB; **Pismo**, pošta po uzoru na YAM (Amiga) i Iris (MorphOS); **Razgovor**, čet i fajlovi na lokalnoj mreži bez naloga, po uzoru na WookieChat; Školska klupa na školskoj mreži |
| [docs/TASKS.sr.md](docs/TASKS.sr.md), [docs/MAP.sr.md](docs/MAP.sr.md) | Novo 28. novembra 2026: program koji radi je **zadatak** (Domar, Neo DOS `TASKS`), **temperatura** pored sata na Traci (po uzoru na BeOS Deskbar i RISC OS ikonsku traku), i **Mapa** sa OpenStreetMap mapama bez interneta gde je svaka adresa u svakom programu mesto |
| [docs/LOOK-AND-KIT.sr.md](docs/LOOK-AND-KIT.sr.md), [docs/INSTALLER.sr.md](docs/INSTALLER.sr.md) | Novo 28. novembra 2026: Neo Kit klase kontrola, ikone, obaveštenja i jedan fajl teme po uzoru na MUI, MagicWB i Enhancer; grafički Instaler sa particijama i ponuda drajvera posle pregleda hardvera |
| [docs/ADVANCED.sr.md](docs/ADVANCED.sr.md) | Novo 28. novembra 2026: jedanaest naprednih funkcija sa zaslugama (meni pri pokretanju, Uređivač pokretanja, Stack & Tile, most za skripte, mrežno štampanje, unija foldera, mrežni disk, Starter Pack, AxRT za 2.0) |
| [docs/NEO-DOS.sr.md](docs/NEO-DOS.sr.md), [docs/EASTER-EGGS.sr.md](docs/EASTER-EGGS.sr.md) | Novo 28. novembra 2026: Neo DOS naredbe iz AmigaDOS-a i MorphOS-a (koraci 245 do 250); strana sa uskršnjim jajima je sada Skrivena škrinja, sa svim skrivenim naredbama na jednom mestu |
| [docs/MORE-IN-EACH.sr.md](docs/MORE-IN-EACH.sr.md) | Novo 28. novembra 2026: pravilo *prvo proširi program, pa dodaj novi*, sa sedam proširenja postojećih programa (koraci 251 do 257) |
| [docs/NEO-BASIC.sr.md](docs/NEO-BASIC.sr.md), [docs/THEMES.sr.md](docs/THEMES.sr.md) | Novo 29. novembra 2026: Neo BASIC sa najboljim iz SuperBASIC-a i Toolkit II, NextBASIC-a i BASIC-a 65 (56 stavki sa zaslugama), teme sa novim ICE Look-om i SymbOS Look-om (koraci 258 do 269) |
| [docs/GRAPHICS.sr.md](docs/GRAPHICS.sr.md), [docs/FILESYSTEM.sr.md](docs/FILESYSTEM.sr.md) | Novo 29. novembra 2026: grafički sloj Neo RTG, Neo for Retro PC, nativni Neo fajl sistem i hendleri za druge diskove (koraci 333 do 344) |
| [docs/HANDOFF.sr.md](docs/HANDOFF.sr.md), [docs/SCHEDULED-CODING.sr.md](docs/SCHEDULED-CODING.sr.md) | Kako nastaviti kodiranje, i kodiranje po rasporedu na sopstvenom PC-ju |

## Na temeljima otvorenog koda

Sve što već postoji kao zreo otvoren projekat uzima se kao temelj, ispočetka se piše samo ono što je novo, a izmene se vraćaju izvornim projektima. Kandidati su Genode na seL4, kod Linux drajvera u izolovanim komponentama, Btrfs i EROFS, Mesa, Smithay, Haiku Interface Kit, PipeWire, Flatpak, QEMU, LLVM i Rust.

**Vraćanje zajednici je standardna funkcija OS-a** (16. decembar 2026): kad god Neo dopunjuje slobodan program koji isporučuje, rad ide jednim redom: **prvo Neo dodaci i servisi** (GIMP i Inkscape u NeoPhoto-u, Kdenlive u NeoFilm-u: dodaci, ekstenzije, šabloni, palete), **posle zakrpa upstream-u**, **fork samo ako upstream odbije**. Svaka izmena je na javnom spisku za upstream, i vidi se u sistemu: Pomoć › *Neo dodaci i upstream*, kartica u Riznici, Neo DOS `UPSTREAM`. I srpski prevodi se vraćaju GNOME i KDE timovima. **Od 17. decembra 2026 na spisku je i Audacity** (Talas, režim Uredi u Gramofonu, korak 867), a od tada je put ka upstream-u **opšti i automatski** za svaki doprinos Neo-a. Gde Neo ima svoj izmenjeni program, nudi samo svoju verziju, ne čistu (NeoPhoto, ne čist GIMP; Talas, ne čist Audacity), i kaže šta je novo i zašto je lakše. Docs drže jedan spisak svih FLOSS doprinosa Neo-a: GIMP, Inkscape, Kdenlive, Audacity, AROS, alati za diskove, NetSurf i srpski prevodi ([docs/UPSTREAM.sr.md](docs/UPSTREAM.sr.md)). *Gradimo na slobodnom softveru i vraćamo.* Koraci 787 (1.0) i 788 (1.1), [docs/UPSTREAM.sr.md](docs/UPSTREAM.sr.md).

## Zajednica

| Gde | Za šta | Link |
|---|---|---|
| Telegram grupa | vesti, devlog uz svaki ISO, pitanja testera (na srpskom, sa temom na engleskom) | [t.me/neoboing](https://t.me/neoboing) |
| Reddit | r/neoboing, objave, slike ekrana, razgovor | [r/neoboing](https://www.reddit.com/r/neoboing/) |
| Odysee | video snimci sistema i NeoBoing plejlista | [@RasVoja](https://odysee.com/@RasVoja:f) |
| GitHub | kod, issues, pull requests | [RasVoja/Neo-OS-Beta-vibecoded](https://github.com/RasVoja/Neo-OS-Beta-vibecoded) |

Ovi linkovi i logo kanala idu na svaki promo materijal (brošure, plakate, demo strane, PDF-ove) i na kraj svakog videa o sistemu. Slike za avatar i baner ovih kanala su u [assets/logo/social/](assets/logo/social/) (vidi [docs/LOGO.sr.md](docs/LOGO.sr.md#slike-za-kanale)).

## Kako pomoći

Počnite od [CONTRIBUTING.sr.md](CONTRIBUTING.sr.md): šta vam treba, kako se gradi i pokreću testovi podizanja i koja pravila izmena mora da poštuje. [docs/STARTER-TASKS.sr.md](docs/STARTER-TASKS.sr.md) navodi dvanaest početnih zadataka, svaki sa svojim testom, i svaki je i issue. Pitanja, ideje i komentari na specifikaciju takođe su dobrodošli kao issues.

---

## Odvojeno: koncept idealnog računara (konceptni hardver)

> **Konceptni hardver. Nije dostupan i nije potreban.** Sve u ovom odeljku je vizija budućeg računara. Ništa od toga ne postoji, i sistem opisan gore ne zavisi od toga.

Ukratko: **Neo 500, 2000 i 4000** i ručni **NeoPocket** (konceptni hardver) su ideja namenskih računara koji bi dolazili sa Neo Boing Platinum OS-om, oko brzog ARM procesora, FPGA i Neo čipova. Na njima bi unapred instaliran sistem bio **jedna mogućnost od mnogih**, a ne uslov; isti sistem radi na bilo kom PC-ju ili ARM ploči. Nijedan model iz oblaka neke kompanije nije ugrađen; Neo asistent (verzija 1.2) je otvoreni model koji radi na tvom računaru. Pravilo koje ih drži odvojeno je u [docs/CONCEPT-COMPUTER.sr.md](docs/CONCEPT-COMPUTER.sr.md).

| Konceptni dokument (konceptni hardver) | Srpski | English |
| --- | --- | --- |
| Porodica računara Neo (pregled) | [PDF](docs/pdf/sr/Neo-pregled.pdf) · [veb](docs/html/sr/neo-porodica.html) | [PDF](docs/pdf/en/Neo-overview.pdf) · [web](docs/html/en/neo-overview.html) |
| Promo brošura | [PDF](docs/pdf/sr/Neo-promo-brosura.pdf) · [veb](docs/html/sr/neo-brosura.html) | [PDF](docs/pdf/en/Neo-promo-brochure.pdf) · [web](docs/html/en/neo-promo-brochure.html) |
| Neo iznutra (tehnička knjiga; tema Kristal sa DJ Nick-om je koncept, mogućnost, a ne dogovor) | [PDF](docs/pdf/sr/Neo-tehnicka-knjiga.pdf) · [veb](docs/html/sr/neo-tehnicka-knjiga.html) | [PDF](docs/pdf/en/Neo-technical-book.pdf) · [web](docs/html/en/neo-technical-book.html) |
| Neo identitet | [veb](docs/html/sr/neo-identitet.html) | [web](docs/html/en/neo-identity.html) |
| Video: konceptni računar (0:55, 720p) | [video](docs/video/sr/Neo-konceptni-racunar-sr.mp4) | [video](docs/video/en/Neo-concept-computer-en.mp4) |
| Neo za svakog (veličine uređaja od ručnog do Neo 4000) | [demo](docs/html/sr/demo/neo-za-svakog.html) | [demo](docs/html/en/demo/neo-for-everyone.html) |

Ovi dokumenti su pisani pre nego što su sistem i koncept razdvojeni, pa mešaju oboje. Biće podeljeni fajl po fajl u kasnijoj izmeni; do tada je sve u njima što traži Neo hardver konceptni hardver.

## Licenca

Neo Boing Platinum OS je slobodan softver pod GNU opštom javnom licencom (GPL), verzija 3 ili (po tvom izboru) bilo koja kasnija. Vidi [LICENSE](LICENSE).

Kod trećih strana koji stoji u stablu pod svojom licencom: `user/vendor/nanomp3-core` (MP3 dekoder u Gramofonu, Rust port minimp3-a, autor Robert B. Langer, MIT ili Apache-2.0); `user/vendor/opuscule` (Opus dekoder u Hi Fi Sound Box-u, Rust port libopus-a, MPL-2.0, uz BSD licencu Xiph.Org-a za original); fontovi u `system/fonts/` (vidi `LICENCES.txt` tamo).
