# Još igara za 1.3 i demoi 2.5D i 3D motora: predlog

[English](GAMES-1.3-PROPOSAL.md) · **Srpski** · Predlog, 23. decembar 2026 · **Usvojeno istog dana**

> **Usvojeno** (vlasnik, 23. decembar 2026: *„Da, sve, sa demoima motora koji rastu u igre u 1.3”*): svaka stavka ispod je u **1.3**, i Velemajstor i demoi A i B, plus Orbita i Arena 22 kao pune igre. Koraci: demoi A do G = 941 do 947, Velemajstor 948, Fliper Kosmos 949, Školsko zvono 960, Ponoćni poker 961, Blok 70 962, Uskoci 963, Potjera 964, Kolo 965, Preferans i Remi 966, Kalemegdan 967, Dijana i izgubljeni gramofon 968, Trolejbus 28 969, Orbita puna igra 970, Arena 22 puna igra 971. Vidi [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md); tekst ispod je predlog kakav je bio.

Vlasnik je napisao (23. decembar 2026): *„Planirali smo više igara, proveri dokumentaciju i 2.5 - 3D demoe motora kao predlog za pune igre.”* Ova strana je **predlog**: ništa ovde još nema broj koraka. Brojevi dolaze kad vlasnik izabere, od sledećeg slobodnog koraka (danas 950); sačuvani opseg 941 do 949 iz [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md) ostaje prazan. Svaki broj rada je **procena** (1 č-m = 160 sati).

Ista pravila kao u [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md): slike i zvuk samo iz CC0 i slobodnih licenci, prerađeni u Neo izgled; SR i EN zajedno; *Win* u tekstu; nijedna prečica i nijedan podrazumevani taster u igri na Z ili Y; svaka igra dobija ikonu u Arkadi i stavku u Neo meni › Igre › Neo igre.

## 1. Šta je već planirano (ne broji se ponovo)

| Igra ili deo | Gde | Korak | Verzija | Oko |
| --- | --- | --- | --- | --- |
| Open Games Pack (polica strategija, Flatpak u Linux kutiji) | [GAMES.sr.md](GAMES.sr.md) | 560 do 565 | 1.0 | 5 č-m |
| Nativni portovi Open Games Pack-a (SDL, OpenGL i Vulkan, 2D i 3D portovi, OpenXcom i OpenRA) | [GAMES.sr.md](GAMES.sr.md) | 566 do 571 | 1.1 | 24 č-m |
| Džojpedi na kabl | ROADMAP-1.0 | 640 | 1.1 | |
| Igre u VR-u kroz Linux kutiju | ROADMAP-1.0 | 666 | 1.2 | |
| `neo-25dgui.library` (izometrija, Voxel Space teren) | [TASK-3D.sr.md](TASK-3D.sr.md) | 796 | 1.1 | 2,5 č-m |
| `neo-3dsound.library` | [TASK-3D.sr.md](TASK-3D.sr.md) | 797 | 1.1 | 2 č-m |
| `neo-3dgui.library` (softverski raster, Vulkan kroz Mesu) | [TASK-3D.sr.md](TASK-3D.sr.md) | 799 | 1.2 | 4 č-m |
| Kristal: režim Dragulji | [TASK-3D.sr.md](TASK-3D.sr.md) | 801 | 1.1 | 1 č-m |
| Atomi (2D i 2.5D; 3D i VR u 1.2) | [TASK-3D.sr.md](TASK-3D.sr.md) | 802 | 1.1 i 1.2 | 2,5 č-m |
| Arena 22 | [TASK-3D.sr.md](TASK-3D.sr.md) | 803 | 1.2 | 3 č-m |
| Orbita (svemirski demo na našem motoru) | [TASK-3D.sr.md](TASK-3D.sr.md) | 804 | 1.2 | 4 č-m |
| Alati za igre i prva tura: Dijanin trag, Šumski Bane, Sputnik 89 | [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md) | 924 do 940 | 1.3 | 23,25 č-m |
| Pasijans i Minolovac, Kristal (osnovna igra) | [GAMES.sr.md](GAMES.sr.md) | 1019 | plan za 1.0, pre 801 | ostaje kako je planirano |

## 2. Igre već imenovane u GAMES.sr.md koje nemaju korak ni verziju

Planirane su 27. i 29. novembra 2026, ali nikad nisu dobile verziju. Predlog: dati im je.

| Igra | Žanr | Predložena verzija | Pravi se na | Oko |
| --- | --- | --- | --- | --- |
| **Velemajstor** | Šah, motor Stockfish (GPL) | 1.2 (mala) | tabla u Neo Kit-u; 3D tabla sa `neo-3dgui.library` kad radni sto ima 3D | 2 č-m |
| **Fliper Kosmos** | Fliper, više stolova | 1.3 | `neo-game.library` + Box2D fizika (MIT) | 3 č-m |
| **Školsko zvono** | Školska avantura u stilu ZX Spectruma, pitanja iz Neo škole | 1.3 | `neo-game.library`, Neo BASIC | 3 č-m |
| **Ponoćni poker** | Karte, 18+, samo odrasli profil | 1.3 | `neo-game.library` | 1,5 č-m |
| **Blok 70** | Pucačina iz prvog lica | 1.3 | ioquake3 (GPL-2.0), vidi demo E ispod | 6 č-m |
| **Uskoci** | Pomorska avantura, Jadran, 16. vek; prvo trgovina i plovidba | 1.3 | `neo-25dgui.library`, vidi demo A | 8 č-m |
| **Potjera** | Trka sa poterom | 1.3 (poslednja, najveća) | `neo-3dgui.library`, vidi demo D; piksel režim za starije PC-jeve | 14 č-m (procena od 29. novembra 2026) |
| | **Ukupno** | 1.2: 2 č-m, 1.3: 35,5 č-m | | **37,5 č-m** |

Warblade Neo otpada (vlasnik, 31. decembar 2026); Sputnik 89 je naša igra u stilu Warblade-a.

## 3. Nove pune igre (nivo nezavisnih studija)

| Igra (radno ime) | Žanr | Srpski ugao | Inspired by | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| **Kolo** | Ritam igra na taktu Gramofona: pogađaj korake igre u ritmu; tvoje pesme iz Gramofona kao nivoi | Kolo, trubači, CC0 rep i rege semplovi iz koraka 872 | Frequency (Harmonix, 2001), StepMania (slobodna, 2001) | 1.3 | 2 č-m |
| **Preferans i Remi** | Tradicionalne igre kartama protiv računara ili prijatelja na LAN-u | Kafanske igre kartama, pravila prvo na srpskom | KPat i KDE igre kartama (Linux, 1990-e), Hoyle Card Games (1989) | 1.3 | 1,5 č-m |
| **Kalemegdan** | Odbrana kulama kroz istoriju beogradske tvrđave, talas po talas | Kalemegdan, Sava i Dunav, istorijski nivoi za Neo školu | Mindustry (slobodna, 2017), Kingdom Rush (2011) | 1.3 | 2,5 č-m |
| **Dijana i izgubljeni gramofon** | Avantura klikni-i-istraži, Neo BASIC komplet za avanture | Beogradski stan iz '85 (izgled Sobe iz koraka 798), Dijana njuši tragove | Lucasfilm SCUMM igre (od 1987), ScummVM (slobodan, 2001) | 1.3 | 3 č-m |
| **Trolejbus 28** | 2.5D vozačka zagonetka: provezi trolejbus kroz liniju na vreme, saobraćaj i putnici | Beogradska trolejbuska linija 28, Slavija i Studentski trg | Mini Metro (2015), OpenTTD (slobodan, 2004) | 1.3 | 2,5 č-m |
| | **Ukupno** | | | | **11,5 č-m** |

Ove igre popunjavaju drugu turu iz koraka 940 (trka: Potjera; ritam: Kolo; tabla i karte: Preferans i Remi).

## 4. Demoi 2.5D i 3D motora koji rastu u pune igre

Demo je mali (nekoliko minuta igre), pokreće se iz Arkada › Neo igre › Demoi, pokazuje jedan deo motora i dolazi sa svojim Neo BASIC ili Rust izvorom kao primer za učenje. Svaki je seme jedne pune igre iznad.

| Demo | Motor | Šta demo pokazuje | Raste u | Licenca | Verzija | Oko |
| --- | --- | --- | --- | --- | --- | --- |
| **A. Luka** (2.5D) | `neo-25dgui.library` (korak 796) | Izometrijska jadranska luka: brodovi dolaze i odlaze, klik za trgovinu, dan i noć | Uskoci | GPL-3.0 (Neo kod), CC0 slike | 1.2 (mali, biblioteka je u 1.1) | 0,75 č-m |
| **B. Preko planina** (2.5D) | Voxel Space teren u `neo-25dgui.library` | Slobodan let iznad visinskih mapa Tare i Durmitora iz otvorenih podataka | igra istraživanja ili letenja | GPL-3.0; algoritam je slobodan za upotrebu (postoje otvorene verzije pod MIT, s-macke/VoxelSpace); visine iz Copernicus DEM ili SRTM (slobodno uz navođenje) | 1.2 (mali) | 0,75 č-m |
| **C. Hodnik** (2.5D) | Raycaster u Neo BASIC-u na `neo-game.library` | Šetnja kroz lavirint sa vratima i sprajtovima, kako su ga crtale igre iz 1992; ceo motor u oko 500 redova BASIC-a | lak režim Bloka 70, lekcija u *Učenju sa Neom* | GPL-3.0 | 1.3 | 0,5 č-m |
| **D. Noćni put** (3D) | `neo-3dgui.library` (korak 799), softverski raster i Vulkan | 3D put kroz brda noću, farovi, jedan auto u poteri; budžet sličice na ekranu | Potjera | GPL-3.0, CC0 modeli kola i puta (Kenney, Quaternius) | 1.3 | 1 č-m |
| **E. Soba u Bloku 70** (3D) | ioquake3 (GPL-2.0) nativno na Neo Kit-u kroz SDL sloj iz koraka 566 | Jedan nivo beogradske zgrade u bloku sa slobodnim slikama | Blok 70 | GPL-2.0 motor; slobodne teksture i modeli (LibreQuake set, licencu proveriti, i CC0) | 1.3 | 1 č-m |
| **F. Sto za fliper** (2.5D) | `neo-game.library` + Box2D (MIT) | Jedan sto u nagnutom pogledu odozgo, prava fizika kugle, platinasta Boing kugla kao kugla | Fliper Kosmos | GPL-3.0 + MIT | 1.3 | 0,75 č-m |
| **G. Provera Godota** (3D) | Godot 4 (MIT) u Linux kutiji | Ista scena kao demo D, napravljena u Godotu, da se uporede brzina i rad sa našim motorom; odlučuje da li velike 3D igre idu na Godot ili na `neo-3dgui.library` | odluka za Potjeru, Arenu 22 i Orbitu | MIT | 1.3 | 0,5 č-m |
| | **Ukupno** | | | | 1.2: 1,5 č-m, 1.3: 3,75 č-m | **5,25 č-m** |

Inspired by: demo diskete Amiga časopisa (1980-e i 1990-e), raycasting Wolfenstein 3D-a (id Software, 1992), Voxel Space Comanche-a (NovaLogic, 1992), Pinball Dreams (Digital Illusions, Amiga, 1992), demo projekti Godota (od 2014).

## 5. Zbir ovog predloga

| Deo | 1.2 | 1.3 | Ukupno |
| --- | --- | --- | --- |
| Već imenovane igre, sada sa verzijom (odeljak 2) | 2 č-m | 35,5 č-m | 37,5 č-m |
| Nove pune igre (odeljak 3) | | 11,5 č-m | 11,5 č-m |
| Demoi motora (odeljak 4) | 1,5 č-m | 3,75 č-m | 5,25 č-m |
| **Ovaj predlog** | **3,5 č-m** | **50,75 č-m** | **54,25 č-m** |

Ako se uzme sve, 1.3 raste sa oko 23 č-m na **oko 74 č-m** (oko 1,3 % od 1.0), a 1.2 za 3,5 č-m (ostaje ispod granice od 250 č-m). Vlasnik bira; onda svaka izabrana stavka dobija broj koraka od 950 nadalje.
