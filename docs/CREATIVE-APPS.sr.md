# Kreativni programi: NeoFilm, NeoPhoto i Album

[English](CREATIVE-APPS.md) · **Srpski** · Plan, osveženo 4. decembra 2026.

> **Slabosti naspram Photoshop-a, Illustrator-a, Premiere-a i Resolve-a, i kako ih zatvaramo** (16. decembar 2026, koraci 841 do 851, u roadmapu od 17. decembra 2026): [APP-GAPS.sr.md](APP-GAPS.sr.md).

Sva tri su **[1.0]**: rade na običnom x86_64 i ARM hardveru i ne čekaju Neo hardver. Svaki prvo radi kao zreo slobodan program u **Linux kutiji** (preko Flatpaka), pod jednostavnim Neo imenom, sa redom „zasnovano na” na uvodnom ekranu, u O programu i u Pomoći ([APP-NAMES.sr.md](APP-NAMES.sr.md)). Neo Kit interfejs dolazi kad radna površina bude postojala. Licence se moraju ponovo proveriti u repozitorijumu svakog projekta pre ubacivanja bilo kog koda.

| Prikazuje se kao | Zasnovano na | Licenca (proveriti ponovo) | Šta radi |
| --- | --- | --- | --- |
| **NeoFilm** | Kdenlive | GPL-3.0+ (neki delovi GPL-2.0+) | Video editor sa vremenskom linijom |
| **NeoPhoto** | GIMP (raster) i Inkscape (vektor) | GPL-3.0+ / GPL-2.0+ | Editor slika, jedna stavka za fotografije i crteže |
| **Album** | gThumb | GPL-2.0+ | Pregledač i organizator slika |

## Imena: NeoFilm i NeoPhoto (4. decembar 2026)

| Staro ime | Novo ime | Zašto |
| --- | --- | --- |
| FilmCraft | **NeoFilm** | ArtCraft (storytold/artcraft, MIT ili Apache-2.0) je u oktobru 2026. izdao svoj video editor koji se zove FilmCraft |
| PhotoCraft | **NeoPhoto** | Ista ArtCraft porodica ima editor slika koji se zove PhotoCraft |

Video i foto programi NBPOS-a preimenovani su 4. decembra 2026. (odluka Vojina), da se ne mešaju sa ArtCraft-ovim FilmCraft-om i PhotoCraft-om, koji su drugi programi drugog projekta. Imena FilmCraft i PhotoCraft na ovim stranama sada znače samo ArtCraft programe. Brza pretraga na vebu nije našla poznat program koji se zove NeoFilm ili NeoPhoto; ovo nije pravna provera žiga. Imena kasnijih profesionalnih izdanja planiranih za Neo 1.1 (ranije zapisana kao „FilmCraft Pro” i „PhotoCraft Pro”, na osnovu ArtCraft-a) odlučena su 24. decembra 2026: zadržavaju svoja imena, FilmCraft i PhotoCraft, uz *by ArtCraft*.

## NeoFilm: video editor (Kdenlive)

- **Plan.** NeoFilm je Kdenlive pod Neo imenom. Zreo je, radi na x86_64 i ARM-u i ima ga na Flathubu, pa može da stigne sa prvim ISO-om koji ima Linux kutiju. Ovo zamenjuje raniju stavku „Montaža (Kdenlive)” iz specifikacije; program je isti, ime koje se vidi je NeoFilm.
- **Neo dodaci.** Otvara fajlove iz Ormara i Albuma, čuva gotove snimke u korisnikov folder Filmovi, koristi Tipove podataka za formate kad budu postojali i prikazuje Neo strane pomoći.
- **Kasnije.** Neo Kit interfejs („NeoGUI”) preko istog motora (MLT). Rust video editor projekta ArtCraft (njegovo ime je FilmCraft, vidi Imena ispod) prati se kao mogući kasniji motor; još je u ranoj fazi (verzije 0.2 do 0.5 u izveštajima). **Odlučeno 24. decembra 2026:** pravi FilmCraft i PhotoCraft dolaze sa Neo GUI-jem u 1.3, kao sobe u NeoFilm-u i NeoPhoto-u (koraci 1324 do 1326, [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md)).
- **Prvo treba.** Linux kutija, zvučni server, GPU ili softversko iscrtavanje preko Mese.

## NeoFilm za današnji video rad (dodato 29. novembra 2026)

Video je jedna od svakodnevnih delatnosti našeg doba: školski projekti, porodični filmovi, kanali, male firme i studiji. Zato je NeoFilm **podrazumevani video program** NBPOS-a, a profesionalni put živi u njemu. Novi program se ne dodaje: profesionalni režimi su režimi NeoFilm-a, a brza konverzija koristi VideoCraft motor (HandBrake i FFmpeg, [EVERYDAY-APPS.sr.md](EVERYDAY-APPS.sr.md)) desnim klikom bilo gde. Sve ovde je **[1.0]**: traži FFmpeg, MLT i grafičke drajvere, nikad Neo hardver.

### Jedan video, tri posla

| Posao | Format koji NeoFilm bira | Zašto |
| --- | --- | --- |
| **Čuvanje i montaža (original)** | **FFV1** u Matroski (MKV), zvuk u FLAC-u | Bez gubitka i otvoren (IETF RFC 9043); filmski arhivi ga koriste; svaka kopija je tačna |
| **Glatko sečenje (proksi)** | **ProRes 422 Proxy ili LT**, ili **DNxHR LB**; mali H.264 na najslabijim mašinama | Svaki kadar stoji sam za sebe, pa premotavanje i sečenje ostaju glatki i na Raspberry Pi 5 |
| **Objava (deljenje i slanje)** | **AV1** (sa Opus zvukom) za veb, YouTube i kopije za deljenje; H.264 za stare uređaje | AV1 je otvoren i bez licencnih naknada i daje manji fajl od H.264 pri istom kvalitetu |

### Kodeci odmah po instalaciji

- Čitanje i pisanje: **H.264**, **H.265/HEVC**, **AV1**, **VP9**, **FFV1**, DNxHR; **ProRes**: čitanje, a pisanje samo kao proksi. Sve preko FFmpeg-a i MLT-a (motor ispod Kdenlive-a).
- Svojstva video fajla u Ormaru pokazuju kodek, veličinu, broj kadrova u sekundi, dubinu boje i prostor boja (video tip podataka, iz `ffprobe`).
- H.264 i H.265 su u nekim zemljama pokriveni patentima. Pre prvog izdanja proveravamo kako se isporučuju (FFmpeg u Linux kutiji, kodeci grafičke kartice ili poseban paket kodeka, kao kod nekih Linux distribucija); ovo je *za proveru*.

### Montaža preko proksija

- Kad je snimak 4K ili veći, ili je mašina spora (Raspberry Pi 5), NeoFilm pravi **proksi fajlove u pozadini** dok ti već radiš. Montiraš lake proksije; konačni izvoz uvek čita **originale u punoj rezoluciji**.
- Jedan prekidač iznad pregleda, **Proksi / Original**, pokazuje šta gledaš. Proksiji žive u kešu koji Domar može da očisti.
- Kdenlive već ima proksi klipove; NBPOS ih čini automatskim i podrazumevanim.

### Hardversko kodiranje i dekodiranje

| Grafika | Kako | Šta radi u hardveru |
| --- | --- | --- |
| **Intel Arc B580** (Battlemage, test mašina) | VA-API i oneVPL (Quick Sync), `xe` drajver, podrška za Battlemage od Linuxa 6.12 | **AV1 kodiranje i dekodiranje**, HEVC i H.264 kodiranje i dekodiranje, VP9 dekodiranje |
| **AMD** (Zen 2 APU, Radeon) | VA-API preko Mese (VCN) | H.264 i HEVC kodiranje i dekodiranje; AV1 kodiranje od Radeon RX 7000 (RDNA 3) |
| **NVIDIA** | NVENC i NVDEC | H.264 i HEVC; AV1 kodiranje od GeForce RTX 40; traži NVIDIA drajver, koji korisnik sam bira da instalira |
| **Raspberry Pi 5** | V4L2 | Samo HEVC dekodiranje; kodiranje ide na procesoru, pa su proksiji ovde najvažniji |

- NeoFilm sam bira motor i pokazuje ga u jednom redu (*Izvoz na Intel Arc-u, AV1*). Bez hardverskog kodera koristi procesor (SVT-AV1, x264, x265). Vulkan Video dolazi kasnije, kad ga drajveri budu imali.
- Domar pokazuje izvoz koji traje kao zadatak, sa motorom i temperaturom.

### Konvertuj u… desnim klikom

- Desni klik na video u Ormaru, Albumu, Pismu ili preuzimanjima Kanala, pa **Konvertuj u…** i preset:
  - **Veb**: AV1 i Opus u WebM-u (ili H.264 MP4 da radi svuda)
  - **Mobilni**: 1080p H.264 ili HEVC, mali
  - **Arhiva**: FFV1 i FLAC u MKV-u, bez gubitka
  - **YouTube**: AV1 ili H.264 sa protokom koji YouTube preporučuje
  - **Za montažu**: ProRes ili DNxHR proksi
- Radi u pozadini, na grafičkoj kartici kad može, vidi se kao zadatak u Domaru, a Dijana ostavi tihu poruku kad je gotovo. **Smart Drop**: spusti video na Pismo i pre nego što pustiš ponudi se *Malo za poštu*.
- Više fajlova odjednom: označi ih sve, isti meni. Neo DOS dobija `CONVERT film.mkv TO web`.

### Šta očekivati (procena, nije mereno)

| Mašina | NeoFilm |
| --- | --- |
| Raspberry Pi 5 (8 GB) | 1080p montaža sa proksijima; izvoz na procesoru, sporiji od realnog vremena |
| AMD Zen 2 PC (referenca) | 4K sa proksijima; 1080p AV1 izvoz na procesoru oko realnog vremena |
| Test mašina: Threadripper PRO 3945WX, 64 GB, Intel Arc B580 | 4K vremenska linija glatka sa proksijima; AV1 izvoz na Arc-u nekoliko puta brži od realnog vremena |

### Inspirisano sa

Cinelerra (Heroine Virtual, Linux, 2002) i njena Cinelerra-GG linija (Linux, 2010-te); proksi i „optimized media” tok rada iz DaVinci Resolve-a (Blackmagic Design, 2010-te); MovieShop / VLab Motion (Macro System, Amiga, 1995: nelinearna montaža, A/B roll prelazi, Motion-JPEG, slobodan pristup snimljenom materijalu); preseti iz HandBrake-a (2003).

### Koraci kodiranja 286 do 291 (oko 9 čovek-meseci)

| Korak | Šta |
| --- | --- |
| 286 | Skup kodeka FFmpeg i MLT u Linux kutiji; video tip podataka (Svojstva iz `ffprobe`); provera licenci kodeka; **prvi deo kodiran** (runda 13, 24. decembar 2026: `VIDEO INFO`, REAL-PC-TEST 4ch) |
| 287 | Prepoznavanje hardverskog motora (VA-API, oneVPL, NVENC, V4L2) i red sa motorom; rezerva na procesoru; **prvi deo kodiran** (runda 13, 24. decembar 2026: `VIDEO MOTOR`, REAL-PC-TEST 4ch) |
| 288 | Automatski proksiji u pozadini, prekidač *Proksi / Original*, izvoz iz originala; keš u Domaru |
| 289 | Tri posla kao preseti izvoza u NeoFilm-u: Original (FFV1), Proksi (ProRes ili DNxHR), Objava (AV1); **prvi deo kodiran** (runda 13, 24. decembar 2026: `VIDEO IZVOZ`, REAL-PC-TEST 4ch) |
| 290 | *Konvertuj u…* u Ormaru, Albumu, Pismu i Kanalu, Smart Drop *Malo za poštu*, `CONVERT` u Neo DOS-u, zadatak u pozadini i Dijanina poruka; **prvi deo kodiran** (runda 13, 24. decembar 2026: `PRETVORI`, REAL-PC-TEST 4ch) |
| 291 | Strane pomoći, HTML demo i kratak video (SR i EN) |

## NeoPhoto: editor slika (GIMP i Inkscape)

- **Plan.** NeoPhoto je tanak Neo omotač sa jednom stavkom na Polici i jednim prvim ekranom: „Uredi fotografiju” otvara GIMP, „Crtaj ili dizajniraj” otvara Inkscape. Korisnik vidi jedan program, NeoPhoto; O programu i Pomoć navode oba programa na kojima je zasnovan.
- **Neo dodaci.** Zajednička lista skorašnjih fajlova, ista mesta za Otvori i Sačuvaj, Neo strane pomoći sa slikama i Lako profil koji krije stručne menije gde programi to dozvoljavaju.
- **Kasnije.** Neo Kit interfejs; mesto „Kist” u paketu Radionica (Krita) ostaje kao opcija za crtanje na tabletu.
- **Prvo treba.** Linux kutija; oba programa su na Flathubu.

## Album: pregledač slika (gThumb)

**Odlučeno 27. novembra 2026: pregledač slika je gThumb, prikazan kao Album.**

- gThumb je slobodan softver (GPL-2.0+), pa može da se isporuči u Neo-u i da se menja.
- Dobija osećaj biblioteke, albuma, foldera i brzih ispravki u Neo stilu: vremenska linija fotografija, albumi kao Blokovi, okretanje, sečenje i ispravka svetla jednim klikom. Veće izmene otvaraju se u NeoPhoto-u.
- Album je i podrazumevani pregledač slika otvorenih iz Ormara, pošte i veba.
- Prvo treba: Linux kutija (ili kasnije izvorni GTK prenos) i Tipovi podataka za formate.

## Redosled

1. Linux kutija sa Flatpakom.
2. Album (gThumb), najmanji i najviše korišćen.
3. NeoFilm (Kdenlive) i NeoPhoto (GIMP i Inkscape); zatim profesionalni video put NeoFilm-a (koraci 286 do 291).
4. Neo Kit interfejsi za sva tri, posle radne površine.
