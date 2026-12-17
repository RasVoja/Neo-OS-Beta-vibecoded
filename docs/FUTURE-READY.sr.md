# Retro, ali spreman za budućnost: napredni hardver kao deo većih funkcija

[English](FUTURE-READY.md) · **Srpski** · Dodato 16. decembra 2026.

> **Retro but future ready.** · *Retro, ali spreman za budućnost.*

Vlasnik je usvojio ovaj moto 16. decembra 2026. U četiri reči kaže šta je ceo sistem: izgled, navike i zabava klasika, na osnovi koja koristi najnoviji hardver kad ga ima. Stoji uz lajtmotiv (*Lako za oko, lako za ruku, lako za rad, i prava zabava*) i podcelinu Retrofutura (*Napred u prošlost*, [RETROFUTURE.sr.md](RETROFUTURE.sr.md)); ne menja ih.

Moto je usvojen, a vlasnik je 17. decembra 2026. rekao **„Da“** koracima iz odeljka 6 (**832 do 840**): upisani su u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Samo docs, još ništa nije kodirano. Sve ovde je **[lite]**, za obične x86_64 i ARM računare. Konceptni računar (Neo 500, 2000, 4000) je odvojen i nije potreban (*konceptni hardver*, [CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md)).

## 1. Četiri pravila koja se ne savijaju

| # | Pravilo | Šta znači u praksi |
| --- | --- | --- |
| R1 | **Sve radi i bez naprednog hardvera** | Svaki posao ima običan put samo na procesoru. Čip ga samo ubrzava, utišava ili produžava bateriju; rezultat je isti (proverava se test fajlovima u CI-u) |
| R2 | **Vidiš koji čip radi i možeš da ga isključiš** | Jedna strana pokazuje svaku jedinicu, koji posao sada radi i prekidač *Isključeno / Auto*; jedan glavni prekidač *Samo procesor* |
| R3 | **Neural API je lokalan i offline** | Modeli su na tvom disku (`LIBS:models/`), neuronska biblioteka od jezgra Tvrđava **ne dobija dozvolu za mrežu**, pa ništa ne može da pošalje ni greškom |
| R4 | **Mozak ne šalje ništa van uređaja**, i u proizvodu **nema AI iz oblaka kompanije** | Jedini asistent je Neo asistent (otvoreni model na tvom računaru, koraci 668 do 672, verzija 1.2) |

## 2. Šta je već planirano, a šta nedostaje

Napredni hardver je već u roadmapu, ali u delovima. Nedostaje ono što ih povezuje: jedno mesto koje vidi svaki čip, jedan način da program traži posao i jedno pravilo kada dodatni čipovi smeju da rade.

| Već planirano | Koraci | Nedostaje (ovaj predlog) |
| --- | --- | --- |
| Profili najnovijih procesora, x86-64 nivoi, P i E jezgra | 633, 658, 660 | Strana običnim rečima: *šta tvoj procesor ume i gde se koristi* (837) |
| Široki vektori (AVX2, AVX-512, Neon, SVE2) u programima | 659 | Instrukcije za šifrovanje, kontrolne zbirove i bitove za sistemske poslove (837) |
| Jake grafičke karte, video mašine, dve karte | 634, 661 | Jedna biblioteka koja daje posao pravoj jedinici, uz rezervu (833) |
| NPU, samo lokalno i podrazumevano isključen | 642 | Pun **Neural API** za svaki program, ne samo za tri posla (834) |
| Neo asistent (llama.cpp, otvoreni model) | 668 do 672 | Deli isti Neural API i iste prekidače (834) |
| Meri, ne pogađaj (`BENCH`) | 662 | Svaka jedinica dobija izmeren rezultat na strani Čipovi (832) |
| 2.5D i 3D radni sto, 3D biblioteke | 796, 799, 800 (predlog) | Kada i kako se 3D sam uključuje na hardveru koji može (838) |
| Mozak (graf sećanja, pravila) | 816 do 822 (predlog) | Gde Mozak radi da ga radni sto nikad ne oseti (835) |
| Fizika (`neo-newton`), 3D zvuk | 797, 829 (predlog) | Prebacivanje na grafičku kartu i zvučni DSP (839) |

## 3. Šta svaka vrsta čipa daje većim funkcijama

| Jedinica | Gde je već ima | Šta radi u NBPOS-u | Rezerva |
| --- | --- | --- | --- |
| **Vektori i posebne instrukcije procesora** | svaki x86_64 i ARM računar od oko 2011. | šifrovanje Trezora i diska (AES-NI, VAES, ARMv8 Crypto), kontrolni zbirovi Vremeplova i Crunch-a (SHA-NI, CRC32C), filteri slike i zvuka (AVX2, AVX-512, Neon), neuronski poslovi na procesoru (AVX-512 VNNI, AMX, Arm i8mm i dot product) | običan kod, isti rezultat |
| **Grafička karta (GPU)** | integrisana u većini računara, posebna u test PC-ju (Intel Arc B580) | 3D radni sto, efekti, NeoPhoto filteri, fizika, neuronski poslovi preko Vulkan compute | crta procesor (GPU klasa 0) |
| **Video mašina** | Intel Quick Sync, AMD VCN, NVIDIA NVENC | izvoz u NeoFilm-u, sličice u Albumu i Ormaru, snimač ekrana, video pozivi | softversko dekodiranje i kodiranje |
| **NPU (neuronska jedinica)** | Intel AI Boost (Meteor Lake, 2023), AMD XDNA (Ryzen AI, 2023 do 2024), Qualcomm Hexagon (Snapdragon X, 2024) | tihi poslovi u pozadini: indeks Mozga, oznake fotografija, diktiranje, OCR, prevodilac | GPU, pa procesor |
| **Zvučni DSP** | novi laptopovi (Intel SOF, SoundWire) | 3D zvuk, uklanjanje odjeka u Razgovoru, efekti Sonic Weapon-a | procesor |
| **Bezbednosni čip (TPM)** | skoro svaki PC od 2016. | ključevi Trezora i stanja Mozga, mereni start | lozinka i fraza za oporavak |
| **Serverske mašine** (Intel QAT, DSA, IAA) | Xeon od 4. generacije (2023), neki Atom C | Crunch kompresija, velika kopiranja u Ormaru, rezervne kopije | procesor (iskreno: obični stoni računari ovo nemaju) |

## 4. Tri velike funkcije kojima ovo služi

### 4.1 3D GUI na hardveru koji to može

Radni sto ostaje **podrazumevano 2D**. Soba 2.5D (796, 798) već radi na GPU klasi 0 preko atlasa sličica. Ovaj predlog dodaje (838) pravilo za **više** kad hardver dozvoli:

| GPU klasa | Šta pokazuju Soba i Svemir | Kako se uključuje |
| --- | --- | --- |
| 0 (bez drajvera) | Soba 2.5D od slika, bez pravog 3D-a | iz birača |
| 1 (integrisana) | 2.5D sa mekim svetlom i senkama nacrtanim jednom | iz birača |
| 2 (starija posebna) | pravi 3D radni sto Svemir, jednostavno svetlo, cilj 60 slika u sekundi | dugme *Probaj 3D*: 30 sekundi uz izmerene slike, pa *Zadrži* ili *Nazad* |
| 3 (moderna, Vulkan 1.3+) | 3D sa opcionim ray-traced senkama i odsjajima (Vulkan ray tracing na Arc B580), isti sto u VR-u (663 do 667) | *Probaj 3D*, pa Prefs › Izgled › Dubina |

Isti fajlovi, meniji, tasteri i Neo DOS komande u svakoj klasi. Ako broj slika padne (toplota, baterija, igra se pokrene), sto sam siđe jednu klasu niže i kaže to na Traci, isti čuvar kao kod efekata (EYE-CANDY.sr.md).

### 4.2 Pametna upotreba Neural API-ja

Jedna biblioteka, `neo-neural.library` (834), za svaki program. Program traži **posao**, ne čip: *pročitaj tekst sa ove slike*, *zapiši šta govorim*, *nađi fajlove koji govore o ovome*, *očisti ovu fotografiju*. Biblioteka bira NPU, GPU ili procesor, kaže koji na strani Čipovi i radi samo sa modelima na disku.

| Program (bez novih aplikacija) | Neuronski posao | Podrazumevano |
| --- | --- | --- |
| Ormar i Traži | pretraga po smislu, ne samo po imenu (lokalni embeddingi) | isključeno, jedan prekidač u Traži |
| Album | oznake za fotografije (more, pas, sneg); lica **isključena** i nikad se ne dele | isključeno |
| NeoPhoto | čišćenje šuma, oštrije uvećanje, izdvajanje subjekta | na zahtev (stavka u meniju) |
| Pero i Quill | diktiranje (whisper.cpp), OCR skena na srpskoj ćirilici i latinici (Tesseract `srp`, `srp_latn`) | na zahtev |
| Prevodilac (desni klik) | LibreTranslate i Argos, modeli na disku | na zahtev |
| Listaj | čitanje naglas (Piper, sa srpskim glasom gde je dovoljno dobar, **proveriti**) | na zahtev |
| Mozak i DreamCatcher | indeks, veze između beleški, kratak sažetak duge beleške | isključeno dok ne uključiš Mozak |

### 4.3 Namenski čipovi za Mozak i sistemski offload

Mozak (816 do 822) radi najbolje kad ga nikad ne osetiš. Korak 835 stavlja njegove teške poslove (indeks, embeddingi, veze) na **najtišu jedinicu**: NPU gde ga ima, inače mala jezgra (E jezgra, Zen 5c, Cortex-A7xx), inače procesor sa niskim prioritetom, i to samo kad računar miruje i radi na struju. Igra, izvoz videa ili baterija ga pauziraju. Budžet mu je isti kao svakom programu (Sculpt budžet, korak 781).

Sistemski offload (836) daje dosadne poslove jedinicama napravljenim za njih: šifrovanje, kontrolne zbirove, kompresiju, velika kopiranja, sličice videa. Korisnik rezultat vidi kao *tiše ventilatore i radni sto koji ne štuca*, a na strani Čipovi vidi i koja jedinica je to uradila.

## 5. Srpski ugao

| Ideja | Srpska ili jugoslovenska strana |
| --- | --- |
| Prijateljska imena jedinica na strani Čipovi | Imena iz koncepta Neo-Amiga čipseta na oba jezika: **Neuron** (NPU), **Zrak** (3D i ray tracing), **Orfej** (zvučni DSP), **Kurir** (kopiranje i kompresija), **Kopernik** (raspoređivač poslova, po Amiga Copper-u). Na običnim PC-jevima to su samo nadimci za prave jedinice, nikad tvrdnje o hardveru koji ne pravimo |
| Srpski prvi u neuronskim testovima | Svaki model se testira na srpskoj latinici i ćirilici pre engleskog: OCR na skenovima javnog dobra sa Wikizvornika (Vuk Karadžić, Njegoš), diktiranje na srpskom govoru, prevodilac SR↔EN; model koji padne na srpskom nije podrazumevan |
| Pozdrav u motou | SR red *Retro, ali spreman za budućnost* na ekranu pokretanja izgleda Srbija i Jugonostalgija |
| Istorija | Mihajlo Pupin (Pupinov kalem, 1899) u pomoći strane Čipovi, kao čovek zbog kog duge linije nose signal: *svaka jedinica na svojoj liniji* |

## 6. Koraci 832 do 840 (u roadmapu od 17. decembra 2026)

Koraci 789 do 805 (otvoren PR #238) i 807 do 831 (otvoreni PR #240 i #241) su zauzeti, pa predlog kreće od **832**. Svaki korak ima mesto u Neo meniju ili Podešavanjima i stavku u pull-down meniju, po pravilima projekta.

| Korak | Šta | Verzija | Procena | Inspired by (izvor, platforma, godina) |
| --- | --- | --- | --- | --- |
| 832 | **Strana Čipovi** *Ko radi šta*: svaka jedinica (jezgra, vektori, GPU, video mašina, NPU, DSP, TPM, serverske mašine) sa opterećenjem uživo, poslom koji radi, izmerenim rezultatom (662) i *Isključeno / Auto*; glavni prekidač *Samo procesor*; mala lampica čipa na Traci dok dodatna jedinica radi. Podešavanja › Ovaj računar › Čipovi (pull-down Podešavanja › Čipovi); Neo DOS `CHIPS`, `CHIPS OFF NPU` | 1.1 | 1,5 č-m | Amiga čipovi Agnus, Denise i Paula (Commodore, 1985) i lampica diska; grafikon GPU-a u Task Manager-u (Microsoft, 2017) i NPU-a (2024); GPU History u Activity Monitor-u (Apple, macOS) |
| 833 | **`neo-accel.library` i `ACCEL:`**: jedan poziv *uradi ovaj posao* (dekodiraj, kodiraj, sažmi, izračunaj zbir, šifruj, zaključi, crtaj), bira jedinicu po profilu (*Tiho*, *Brzo*, *Baterija*), uvek se vraća na procesor; drajveri ubrzivača u `DEVS:` kao svaki drugi drajver (pravilo modularnosti) | 1.1 | 3 č-m | AHI (Martin Blom, Amiga, 1996) i Picasso96 (Amiga, 1996), prenosivi po zamisli; OpenCL (Khronos, 2009); oneAPI (Intel, 2019) |
| 834 | **Neural API `neo-neural.library`**: pozadine ONNX Runtime, OpenVINO i llama.cpp (Vulkan), modeli kao paketi u `LIBS:models/` sa prikazanom licencom i veličinom; bez dozvole za mrežu; poslovi iz 4.2 u postojećim programima; Neo asistent (668) koristi istu biblioteku | 1.1 (asistent 1.2) | 4 č-m | Core ML (Apple, iOS, 2017); Android NNAPI (Google, 2017); Windows ML (Microsoft, 2018); Argos Translate (2020) |
| 835 | **Mozak na tihoj jedinici**: poslovi Mozga i DreamCatcher-a na NPU-u, pa na malim jezgrima, samo kad računar miruje i radi na struju, pauza za igre i bateriju; strana Čipovi kaže *Mozak radi na: Neuron* | 1.1 (posle 816) | 1,5 č-m | Amiga Copper koji radi pored 68000 (1985); analiza fotografija dok se puni (Apple, iOS 10, 2016) |
| 836 | **Sistemski offload**: šifrovanje Trezora i diska na AES jedinicama, zbirovi Vremeplova i Crunch-a na SHA i CRC32C, Crunch na Intel QAT gde ga ima, velika kopiranja u Ormaru na DSA (samo Xeon), sličice na video mašini, raspakivanje podataka igara na GPU-u | 1.1 | 2,5 č-m | Amiga Blitter (1985); Intel QuickAssist (Intel, **godinu proveriti**); DirectStorage GPU dekompresija (Microsoft, 2022) |
| 837 | **Šta tvoj procesor ume, običnim rečima**: O sistemu › Ovaj računar › *Sposobnosti* navodi svaku porodicu instrukcija kao rečenicu (*Šifrovanje: hardversko, AES-NI*) i gde je sistem koristi; Neo DOS `CPU CAN`; nadovezuje se na 633 i 659, dodaje kripto, CRC, GFNI, BMI2, AMX i Arm crypto | 1.1 | 1,5 č-m | SetPatch i provera 68881 (Commodore, AmigaOS, 1985 do 1990); CPU-Z (CPUID, 2000) |
| 838 | **3D kad hardver može**: tabela klasa iz 4.1, *Probaj 3D* sa izmerenim slikama, čuvar koji spušta klasu, opciono ray-traced svetlo na klasi 3; nadovezuje se na 796, 799, 800 | 1.2 | 3 č-m | File System Navigator (SGI, IRIX, 1992); Project Looking Glass (Sun, 2004); BumpTop (2009); Compiz kocka (Linux, 2006) |
| 839 | **Fizika i 3D zvuk na čipu**: `neo-newton` (829) na GPU compute, `neo-3dsound` (797) na zvučnom DSP-u gde ga ima, oba sa istim rezultatom kao na procesoru | 1.2 | 2 č-m | PhysX (Ageia, 2006); A3D (Aureal, 1997); EAX (Creative, 1998) |
| 840 | **Moto u proizvodu i promociji**: *Retro, ali spreman za budućnost* na ekranu pokretanja, u O sistemu i brošuri; HTML demo strane Čipovi i kratak video (render na milestone-u) | uz 832 | 1 č-m | / |
| | **Ukupno** | | **oko 20 č-m** | |

Od 20 č-m, oko 15,5 je za 1.1 i 4,5 za 1.2 (838, 839 i njihov deo 840). Ništa ne ulazi u 1.0, pa se veličina 1.0 ne menja.

## 7. Odluke (donete uz „Da“, 17. decembra 2026, kako je predloženo)

| # | Pitanje | Predlog |
| --- | --- | --- |
| D1 | Koraci 832 do 840 u roadmap ovako kako su napisani? | Da, 832 do 837 u 1.1, 838 i 839 u 1.2 |
| D2 | Neuronske funkcije podrazumevano isključene, svaka sa svojim prekidačem? | Da, osim stavki u meniju na zahtev, koje rade samo kad ih izabereš |
| D3 | Prijateljska imena čipova (Neuron, Zrak, Orfej, Kurir, Kopernik) na strani Čipovi? | Da, uz pravo ime pored svakog (*Neuron: Intel AI Boost*) |
| D4 | Srpski red motoa | *Retro, ali spreman za budućnost* (rezerva: *Retro, a spreman za sutra*) |
