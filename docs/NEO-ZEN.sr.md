# Neo Zen i Neo Anywhere

*Dodato 30. novembra 2026. Strana plana; ništa ovde još nije kodirano. Koraci 390 do 396 ([1.0]). Činjenice koje nismo mogli da potvrdimo označene su sa **treba proveriti**.*

[English](NEO-ZEN.md)

Amiga korisnici odavno pričaju o „Zenu Amige": mirnom osećaju sistema koji je mali, brz, otvoren korisniku i pun sitnih detalja za koje se vidi da je nekome bilo stalo. Vlasnik je tražio isti duh kao imenovani princip NBPOS-a, **Neo Zen**, sa parolom, planom promo videa i pregledom onoga što Amiga korisnici i danas hvale. Ova strana nosi i **Neo Anywhere** i jednu vedru, proverenu reč o vremenima kad je jednom starom imenu obećano mnogo, a urađeno malo.

Izvori čitani za ovu stranu (otvarani 29. i 30. novembra 2026): strane „Zen of Amiga" na [anticusa.wordpress.com/zen-of-amiga](https://anticusa.wordpress.com/zen-of-amiga/) i [tema „Zen of Amiga" na foss.rs](https://foss.rs/index.php?threads/zen-of-amiga.2370/), [Amiga documents](https://sites.google.com/site/amigadocuments/), [amigazen.com](https://www.amigazen.com/), [AmigaNG: Amiga Anywhere](https://amigang.com/amiga-anywhere/) i [softver](https://amigang.com/software2/), [Amiga resources 2012](https://anticusa.wordpress.com/amiga-resources-2012/), [Epsilon's World](https://www.epsilonsworld.com/) i OSnews, [Little things that made Amiga great](https://www.osnews.com/story/132660/little-things-that-made-amiga-great/). Nekoliko ovih strana nije moglo da se pročita do kraja sa mašine za gradnju; sažetak svake **treba proveriti** na samoj strani pre nego što se citira u marketingu.

## 1. Šta Amiga korisnici vole i hvale

Skupljeno sa gornjih strana i iz Amiga User Interface Style Guide (Commodore, 1991). Ovo su stvari koje se stalno ponavljaju, ne citat jedne osobe.

| Šta korisnici hvale | Zašto je važno | Gde NBPOS to već ima ili će imati |
| --- | --- | --- |
| **Pravi multitasking u vrlo malo memorije** (preemptivni, u 512 KB, 1985) | mašina se nikad nije osećala „zauzeto"; radio si dok je ona radila | kernel Tvrđava sa poslovima po procesoru (koraci 121 do 130); cilj radne površine 400 do 600 MB ([FEATURES.sr.md](FEATURES.sr.md) odeljak 4) |
| **Workbench i Shell su ravnopravni** | miš za većinu, tastatura za one koji hoće, oboje potpuno podržani | Neo DOS pored radne površine, LoadWB/LoadDesk ([NEO-DOS.sr.md](NEO-DOS.sr.md)) |
| **Čitljiv start** (`S:Startup-Sequence`, `User-Startup`) | mogao si da vidiš, promeniš i popraviš kako ti računar startuje | Uređivač starta sa cenom svakog reda (jedinstvena mogućnost 21) |
| **Assign-ovi i logička imena** (`FONTS:`, `LIBS:`, `WORK:`) | mesto ima ime, ne slovo diska | `ENV:`, `GOST:`, `DEVS:` rukovaoci ([FILESYSTEM.sr.md](FILESYSTEM.sr.md)) |
| **RAM disk koji raste i smanjuje se** | brz prostor za usputni rad bez podešavanja | `RAM:` u Neo DOS-u |
| **Datatipovi** | svaki program otvara svaki format slike, zvuka i teksta čim se instalira jedan datatip | mreža kao datatip, Pametno spuštanje pretvara usput (jedinstvene mogućnosti 12 i 15) |
| **ARexx portovi** | programi razgovaraju malim skriptama | Neo BASIC i plan porta za skripte ([NEO-BASIC.sr.md](NEO-BASIC.sr.md)) |
| **Commodities i prečice** (Exchange, FKey) | mali pomoćnici koje pališ i gasiš | rezidenti sa Dijanom ([RESIDENTS.sr.md](RESIDENTS.sr.md)) |
| **Ekrani koji se povlače nadole** | dva programa preko celog ekrana odjednom, rukom | Amiga povlačenje ekrana (korak 128, jedinstvena mogućnost 2) |
| **Mali, oštri programi** (DOpus, MUI, YAM, IBrowse, OctaMED, ProTracker, PPaint, DeluxePaint) | jedan posao, dobro urađen, često od jedne osobe | Ormar Pro, Pero, Pismo, Sonic Weapon, Arkadna sala ([APP-NAMES.sr.md](APP-NAMES.sr.md)) |
| **Oznake verzije** (`VERSION`, `$VER:`) | svaki fajl kaže šta je | `VER` u Neo DOS-u, svaki program ima `$VER:` (korak 137) |
| **Prijateljska zajednica i osećaj „našeg" računara** | ljudi pomažu jedni drugima, pišu vodiče, čuvaju stare mašine | otvoren repo, početni zadaci, strane *Ako dolaziš sa…* ([HELP.sr.md](HELP.sr.md)) |
| **Radi svuda** (UAE, Amiga Forever, Amiga Anywhere, AmigaNG sistemi na PPC i x86) | Amiga živi dalje u emulatorima i novim sistemima | Arkadna sala sa FS-UAE, Neo Anywhere (odeljak 4) |

Šta korisnici današnjih sistema nalik Amigi (AmigaOS 4, MorphOS, AROS, kako ih navodi AmigaNG) najviše hvale, sa strana softvera i resursa: **trenutan start** sistema i programa, **jedan dosledan alat za prozore** (MUI ili Zune) u svim programima, **lagani pregledači i pošta** pravljeni za platformu (Odyssey, IBrowse, YAM, SimpleMail), **muzički trekeri i alati demo scene** i **portovi slobodnih igara** (tačne spiskove programa **treba proveriti** na svakoj strani). Žalbe su takođe iskrene: malo modernih pregledača, malo novog hardvera i mali broj programera. NBPOS uči iz oba: mir vredi kopirati, izolaciju ne, zato Linux kutija ([FEATURES.sr.md](FEATURES.sr.md)) donosi današnje pregledače i kancelarijske programe od prvog dana.

## 2. Princip Neo Zen

Deset kratkih redova. Namenjeni su savetima na početnom ekranu, prozoru O sistemu, dobrodošlici pri prvom startu i svakom programeru koji dodaje mogućnost.

1. **Start za par sekundi.** Ako se radna površina pali duže nego što se sipa kafa, to je greška.
2. **Malo je mogućnost.** Svaki megabajt mora da zasluži mesto; osnovni sistem kaže koliko je velik.
3. **Korisnik ima kontrolu.** Ništa se ne pokreće, ne ažurira i ne šalje bez pitanja, i sve može da se vrati.
4. **Svoj računar možeš da pročitaš.** Start, podešavanja i dnevnici su običan tekst na običnim mestima.
5. **Miš i tastatura su ravnopravni.** Svaka radnja ima meni, taster i Neo DOS komandu.
6. **Jedan program po poslu, više u njemu.** Dodaj režime i kartice, ne još jednu aplikaciju.
7. **Svaki fajl se otvara svuda.** Formati su posao sistema (datatipovi), ne svakog programa.
8. **I đavo i anđeo su u detaljima.** Zvuk, savet, zapamćen položaj prozora; posao sačuvan tamo gde si stao, tvoje vreme sačuvano, fokus vraćen na rad: mala pažnja, svaki dan.
9. **Tiho po osnovi.** Bez nametanja, bez dosađivanja, bez reklama; Dijana govori kad je pitaš.
10. **Zabava je dozvoljena.** Uskršnja jaja, retro izgledi i igre su deo sistema i mogu da se isključe.

Stoji pored zvaničnog lajtmotiva (*Lako za oko, lako za ruku, lako za rad, i prava zabava*, [FEATURES.sr.md](FEATURES.sr.md) odeljak 6): lajtmotiv kaže šta osećaš, Neo Zen kaže kako to gradimo.

Inspirisano: „Zen of Amiga" kako su ga zapisali Amiga korisnici (gornje blog strane, godine **treba proveriti**), Amiga User Interface Style Guide (Commodore, 1991), „The Zen of Python" (Tim Peters, PEP 20, 2004) i „The Zen of Palm" (Palm, 2003).

### Parola i nadimak

Glavna parola: **Neo Zen: manje čekanja, više stvaranja.**

Druge za video i brošuru:

- *Mali sistem, veliki mir.*
- *Lagan u bajtovima, bogat u navikama.*
- *Ceo OS ti stane u glavu.*
- *Nije presvlaka. Nego promišljanje.* (vidi odeljak 5)
- *Najavljujemo ono što isporučimo.* (vidi odeljak 5)

**Parole za Pregledač (1.2)**, uvek u paru i uvek na oba jezika: *Kraj ratova pregledača* (*End of Web Wars*) i **Mirno pregledanje, tvoja pravila.** (engleski: *Calm browsing, your rules*). Druga parola nosi ideju Neo Zena u Pregledač: tri motora koje sistem bira za tebe (WebKit, Gecko, Chromium), podrazumevana pretraga bez AI odgovora (Mojeek), nikad Google kao podrazumevani. Bez superlativa koji Neo porede sa drugim pregledačem po imenu (na primer „najbolji zen od svih pregledača", što upućuje na pregledač Zen): to se ne može pokazati pre izdanja (vlasnik, 12. decembar 2026). Ceo Pregledač za 1.0, 1.1 i 1.2, sa scenarijom promo videa, je u [BROWSER.sr.md](BROWSER.sr.md).

**Nadimak:** „**mirni OS**" (*the calm OS* na engleskom), kao u „Neo Boing Platinum OS, mirni OS". Kratko, kaže ideju Zena bez reči Amiga i, koliko pretraga pokazuje, nije ime tuđeg proizvoda (**treba proveriti** pre štampe).

## 3. Neo Zen promo video (scenario, nije renderovan)

Oko 75 sekundi, SR i EN verzija, 1920×1080, Dijana kao vodič. Renderuje se tek na prekretnici (pravilo za video); ovo je plan.

| Vreme | Slika | Reči (SR) |
| --- | --- | --- |
| 0–6 s | Taman ekran, jedan blag zvuk, platinasta loptica se otkotrlja | „Sećaš se kad je računar bio spreman pre tebe?" |
| 6–15 s | Pravi start NBPOS ISO-a u QEMU-u, štoperica u uglu | „Neo Boing Platinum OS se pali za par sekundi." |
| 15–25 s | Neo DOS i radna površina jedno pored drugog; isto kopiranje mišem, pa sa `COPY` | „Miš i tastatura su ravnopravni." |
| 25–35 s | Otvara se Uređivač starta, svaki red sa cenom u milisekundama | „Svoj računar možeš da pročitaš." |
| 35–45 s | Ekran povučen nadole kao na Amigi, dva programa odjednom | „Stare navike, današnji hardver." |
| 45–55 s | Pametno spuštanje: slika spuštena na Pero pretvara se u pravi format | „Svaki fajl se otvara svuda." |
| 55–65 s | Deset redova Neo Zena prolazi sitnim slovima, Dijana klima glavom | „Mali sistem, veliki mir." |
| 65–75 s | Logo, ime, *mirni OS*, adresa repoa, napomena „konceptni hardver nije potreban" | „Neo Zen: manje čekanja, više stvaranja." |

Pravila za video: deo o OS-u pokazuje samo ono što radi danas ili je jasno označeno *planirano*; bez Neo 500/2000/4000 hardvera u ovom videu; bez slike Boing lopte (ime je samo reč u čast, vidi [MASCOT.sr.md](MASCOT.sr.md)); muzika iz Neo teme.

## 4. Neo Anywhere

Ideja Amiga Anywhere (Amiga Inc. sa intent sistemom Tao Group-a, oko 2001; godine **treba proveriti**) bila je da jedan mali fajl programa radi na mnogo vrsta procesora. AmigaNG ima stranu o tome ([amigang.com/amiga-anywhere](https://amigang.com/amiga-anywhere/)). NBPOS već planira dva dela ovoga, pa ova strana samo ih vezuje pod jednim imenom i dodaje ono što fali:

- **Neo Anywhere programi** (WebAssembly sa WASI, jedan fajl za x86_64 i ARM, jednom preveden pri instalaciji): opisano u [MORPHOS.sr.md](MORPHOS.sr.md), koraci 353 i 354.
- **Prozor u moj Neo** i **Neo u kartici** (tvoja radna površina u pregledaču, živa demo radna površina u WebAssembly-ju): opisano u [MODERN-OS.sr.md](MODERN-OS.sr.md), korak 355.

Novo ovde (koraci 393 i 394):

- **Jedno ime, jedna značka.** Program koji radi na oba procesora i u pregledaču dobija značku *Anywhere* u Riznici i u svom prozoru O programu, pa korisnik zna da će igra ili školska vežba raditi i na Raspberry Pi 5 i na demo strani.
- **Ponesi svoj Neo.** USB ključ napravljen instalerom čuva tvoja `ENV:` podešavanja, beleške iz Hvatača snova i Anywhere programe; utaknut u drugi NBPOS računar (Intel ili ARM), otvara istu radnu površinu kao sesiju gosta i ne ostavlja ništa za sobom. Inspirisano: Amiga Anywhere (2001), Puppy Linux fajlovi za čuvanje (2005), Tails trajna memorija (2009).
- **Nikad tuđi oblak.** Anywhere znači *na tvojim mašinama*: bez naloga, bez našeg servera, radi i kad se izvuče mrežni kabl (isto pravilo kao u MODERN-OS.sr.md).

## 5. Sa osmehom: Commodore USA i Commodore OS

Mala, poštena napomena za brošuru i stranu o klasicima. Hoćemo da šale budu ljubazne, istinite i o obećanjima, ne o ljudima.

**Šta smo mogli da potvrdimo (izvori sa weba, 29. i 30. novembra 2026):**

- **Commodore USA** je bila mala firma na Floridi, osnovana 2010, osnivač Barry Altman, koja je licencirala ime Commodore i prodavala obične PC računare u kućištima u retro stilu (PC u obliku tastature Commodore 64 i drugi). Izvor: [Wikipedia: Commodore USA](https://en.wikipedia.org/wiki/Commodore_USA), [C64-Wiki](https://c64-wiki.com/wiki/Commodore_USA).
- U **martu 2012** najavila je **Amiga Mini**, mali PC sa do Core i7, 16 GB i Blu-ray uređajem, koji pokreće **Commodore OS Vision**, **Linux distribuciju zasnovanu na Linux Mint-u** sa retro izgledom, ne AmigaOS. Štampa ga je tada zvala „bezličnim" i „na Linuxu". Izvori: [The Register, 22. mart 2012](https://www.theregister.com/2012/03/22/commodore_usa_outs_amiga_mini_desktop_pc/), [Slashdot](https://hardware.slashdot.org/story/12/03/22/1241200/amiga-returns-with-lackluster-linux-powered-mini-pc), [Wikipedia: Commodore OS](https://wikipedia.com/wiki/Commodore_OS), [Lunduke: Remembering the Linux-based Commodore OS](https://lunduke.substack.com/p/remembering-the-linux-based-commodore).
- Barry Altman je preminuo krajem 2012, a firma je ubrzo stala (amiga-news.de, januar 2013). Da li je ijedan Amiga Mini stigao do kupaca u većem broju **treba proveriti**; [anticusa blog](https://anticusa.wordpress.com/amiga-mini-is-dead-already-as-well-as-cos-is-non-compatibile-to-many-standard-x64-machines/) je pisao da je Amiga Mini „već mrtav" i da Commodore OS ne radi na mnogim običnim x64 mašinama (stav bloga, nismo testirali).

**Pravilo tona:** bez šala na račun Barry-ja Altmana ili bilo koga lično; on je preminuo, a mnogo ljudi je tada jednostavno volelo staro ime. Šala je o razlici između plakata i proizvoda, a to je lekcija koju čuvamo i za sebe.

**Parole koje prolaze pravilo (SR):**

- *Nije presvlaka. Nego promišljanje.* Svaki prozor u NBPOS-u crta Neo Kit; Linux kutija je gost, ne sloj farbe.
- *Najavljujemo ono što isporučimo.* Svaka mogućnost u dokumentaciji nosi [done], [1.0] ili „koncept"; ISO je tu da se proba danas.
- *Nasleđe je u navikama, ne u logou.*
- *Amiga osećaj koji stvarno možeš da skineš.*
- *Bez nostalgije debele koliko nalepnica.*

**Naša lekcija** (rečeno otvoreno u brošuri): NBPOS je na 0,84% procene, radi u QEMU-u i na jednom pravom Threadripper-u, a ARM grana nije testirana na pravim pločama. Pošto se šalimo sa preteranim obećanjima, ne smemo ih davati: strana poređenja ([COMPARISON.sr.md](COMPARISON.sr.md)) jasno kaže šta je samo plan.

## 6. Koraci plana

| Korak | Šta | Procena |
| --- | --- | --- |
| 390 | **Neo Zen u sistemu:** deset redova kao saveti koji se smenjuju na početnom ekranu i u Dijaninom *Da li si znao?*, strana *Neo Zen* u Pomoći, red u O sistemu; SR i EN **Prvi deo kodiran (17. decembar 2026), REAL-PC-TEST 4by.** | 0,3 čovek-meseca |
| 391 | **Zen provere za programere:** `scripts/zen-check` javlja veličinu osnovne slike, vreme od starta do radne površine u QEMU-u i memoriju na radnoj površini, i obara CI kad promena to poveća preko zadate granice **Prvi deo kodiran (17. decembar 2026), REAL-PC-TEST 4by.** | 0,5 čovek-meseci |
| 392 | **Neo Zen video i demo strana:** scenario iz odeljka 3 renderovan na sledećoj prekretnici, plus mala HTML strana „Neo Zen" sa deset redova i živom štopericom starta (SR i EN) | 0,4 čovek-meseca |
| 393 | **Značka Anywhere** u Riznici i O programu, test da program sa značkom radi na x86_64, ARM-u (QEMU) i u pregledaču | 0,3 čovek-meseca |
| 394 | **Ponesi svoj Neo:** sesija gosta sa USB ključa sa `ENV:`, Hvatačem snova i Anywhere programima, ništa ne ostaje na domaćinu | 1 čovek-mesec |
| 395 | **Brošura i strana o klasicima:** parole iz odeljka 5, tabela poređenja, nadimak *mirni OS* | 0,2 čovek-meseca |
| 396 | **Grafikon poređenja u promo materijalu:** grafikon iz [COMPARISON.sr.md](COMPARISON.sr.md) (`docs/img/comparison-sr.svg`, PNG za štampu) u brošuri, na strani o klasicima i na poslednjem slajdu Neo Zen videa, uvek sa redom *procena, ne test*; ponovo se crta kad se ocena promeni | 0,1 čovek-meseca |

Ukupno oko 2,8 čovek-meseci, još nije dodato u procenu od 5 350 čovek-meseci. Sve [1.0]; bez novih programa.

## 7. Inspirisano

- Zen of Amiga, kako su ga zapisali Amiga korisnici (anticusa blog, foss.rs; godine treba proveriti)
- Amiga User Interface Style Guide (Commodore, 1991)
- The Zen of Python (Tim Peters, 2004)
- The Zen of Palm (Palm, 2003)
- Amiga Anywhere (Amiga Inc. i Tao Group, 2001)
- Puppy Linux fajlovi za čuvanje (2005), Tails trajna memorija (2009)
