# Neo Boing Platinum OS: sažeti meniji, rad po zadatku i eksperimentalni 3D/2.5D GUI

Analiza od 16. decembra 2026, **vlasnik je usvojio iste večeri** (*"Implementiraj sve i rezerviši korake"*): koraci **789 do 805** su rezervisani u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), a odluke O1 do O6 na kraju su prihvaćene kako su predložene. Samo dokumentacija, ništa još nije kodirano. Engleski: [TASK-3D.md](TASK-3D.md).

**Kratak odgovor u tri rečenice**

1. Podmeniji ostaju samo kao jedan nivo i samo za duge, istorodne liste; sve ostalo vodi u **čvorišta (hubove)** u jednom Prefs prozoru, sa 3-5 laganih izbora i dugmetom *Više…*.
2. Neo već ima većinu delova "OS-a po zadatku" (DreamCatcher, Neo Razvodnik, Pametno spuštanje, snimanje stanja, Šta sam promenio, Pitaj Neo); fali im jedan zajednički objekat: **Zadatak**, koji DreamCatcher otvara i zatvara.
3. Za 3D: **radni sto ostaje 2D**, dodaje se **2.5D "Soba"** kao pogled za orijentaciju i **prostorni zvuk** kao tihi pomoćnik; puni 3D ide u 1.2, uz GPU drajver i VR (663-667).

---

## 1. Prefs čvorišta i meniji

### 1.1 Šta danas imamo

| Šta | Stanje |
|---|---|
| Korak 699 | Jedan **Prefs** (svakodnevno, kategorije) + **Advanced Prefs**, zajednička pretraga, meniji 5-7 stavki. Prvi deo kodiran u S-165 (Neo DOS `PREFS`, `ADVANCED`, `FIND`), grafički prozor čeka Neo Kit 617-619 |
| Korak 783 | *Šta sam promenio* (CHANGES) |
| Profili 1.1 | Dete / normalno / pro |

### 1.2 Predlog: dva nivoa, ne više

| Nivo | Šta korisnik vidi | Pravilo |
|---|---|---|
| **Prefs početna** | 8 velikih pločica-čvorišta + pretraga na vrhu | Bez podmenija. Pločica pokazuje trenutno stanje ("Tema: Platinum, Mirno") |
| **Čvorište** | 3-5 **laganih izbora** kao kartice sa živim pregledom (npr. 4 sličice teme) | Promena odmah, traka *Vrati* 10 s |
| **Više…** | Ostala podešavanja tog čvorišta se **rasklope na istom mestu** | Nema novog prozora, nema trećeg nivoa |
| **Napredno** | Prekidač na dnu istog prozora (Advanced Prefs je mod, ne drugi program) | Pro profil ga ima uključenog |

Predlog osam čvorišta: **Izgled**, **Zvuk**, **Mreža**, **Jezik i tastatura**, **Ekran i napajanje**, **Uređaji**, **Korisnik i profili**, **Privatnost i sigurnost**.

### 1.3 Pull-down meniji: da li podmeniji ostaju?

| Ostaje podmeni | Vodi u čvorište |
|---|---|
| Skorašnji fajlovi, lista tema, jezik, Otvori pomoću | Svaka stavka "Podešavanja…" u programu (npr. *Prikaz › Podešavanja prikaza…* otvara čvorište Izgled na pravom mestu) |
| Najviše jedan nivo, najviše 7 stavki | Sve što ima prekidače i klizače |

Pravilo: **meni bira, čvorište podešava.** Duboki link radi i iz Neo DOS-a: `PREFS izgled/tema`.

### 1.4 Šta je bolje od Androida i Windowsa

| Problem kod njih | Neo rešenje |
|---|---|
| Ista stvar na dva mesta (Windows: Settings i Control Panel) | Svako podešavanje ima **jedan dom**; drugi ulazi su samo prečice |
| Ne znaš šta si promenio | Traka *Vrati* + lista *Šta sam promenio* (783) |
| Pretraga zna samo tačnu reč | Sinonimi SR (ćir/lat, ekavski/ijekavski) i EN: "pozadina", "tapet", "wallpaper" daju isto |
| Skriveni naprednjački svet | Uz svako podešavanje sitno piše Neo DOS ekvivalent (`SETENV look roots`), pa korisnik uči komandnu liniju usput |
| Gomila izbora za početnika | Gotovi setovi na vrhu čvorišta: *Za decu*, *Za posao*, *Za igru*, *Tiho veče* |

**Inspired by:** AmigaOS Prefs fioka (Commodore, Amiga, 1985); MUI podešavanja (Stefan Stuntz, Amiga, 1993); Mac OS X System Preferences (Apple, 2001); Android Settings (Google, 2008, Material 2014); Windows 11 Settings (Microsoft, 2021); KDE System Settings (KDE, 2008).

**Srpski ugao:** čvorište *Jezik i tastatura* ima na prvom mestu izbor **ćirilica / latinica / obe uživo**, ekavski/ijekavski i "Srbija" raspored; set *Kao kod kuće* (srpski, 24 h sat, dan.mesec.godina, dinar, ponedeljak prvi).

---

## 2. Moderne GUI paradigme: šta uzeti, a ostati Neo

Neo filozofija ostaje: **offline, bez AI iz oblaka, korisnik vidi i odobrava, Neo Zen (mirno podrazumevano), program raste umesto novih aplikacija.**

| Paradigma | Uzimamo | Ne uzimamo | Šta već imamo | Gde ide |
|---|---|---|---|---|
| **Generative UI** | "Sastavi mi panel": Pitaj Neo bira samo iz **zatvorenog skupa** Neo Kit delova (dugme, lista, grafikon) i snima ga kao `.neoui` fajl koji korisnik vidi i menja | UI koji se menja sam, nepredvidivo | Pločice (Tiles), Neo BOOPSI (opcija D za 1.1) | Neo Kit, DreamCatcher |
| **Intent / agentni** | Traka **"Šta želiš da uradiš?"**: glagol + predmet ("smanji ove slike i pošalji Marku"). Prvo pravilima (rečnik glagola), kasnije uz Pitaj Neo. Uvek **plan pre izvršenja** | Agent koji sam klikće bez pitanja | Neo Razvodnik (Plan 9 plumber), Pametno spuštanje, Watch me, `AUTOMATE` | Find/Pitaj Neo, Neo DOS `DO` |
| **Prostorni 3D** | 2.5D *Soba* za pregled, 3D u 1.2 | 3D kao obavezan radni sto | VR koraci 663-667 | Radni sto (Cabinet) |
| **Multimodalni unos** | "Ovo/ovde": glas + ono što je pod mišem ili prstom | Praćenje pogleda kao obaveza | SPEAK, glasovne komande (325-330), dodir 693 | Neo Kit, SPEAK |
| **Zero-UI / ambijent** | Okidači iz samog računara: vreme, baterija, mreža, priključen uređaj ("kad uključim fotoaparat, otvori uvoz") | Biometrija, stalni mikrofon, kamera koja posmatra | `AUTOMATE`, Domar | Prefs › Privatnost: sve isključeno dok korisnik ne uključi |
| **Progressive disclosure** | Čvorište › Više… › Napredno; profili dete/normalno/pro | Meniji koji sami skrivaju stavke (Office 2000 "personalizovani meniji" su zbunjivali) | 699, profili | Svuda |
| **Context awareness** | *Fokus* mod po zadatku, gušći ekran za pro, krupniji za dete, tamno uveče | Pogađanje bez objašnjenja | Efekti po GPU klasi, profili | Prefs, Traka |
| **Human-in-the-loop** | Svaka automatska radnja: šta, zašto, koliko je sigurno, **Poništi** | Tihe radnje | Šta sam promenio (783), Vremeplov, Mapa sistema (779) | Svuda, obavezno |

**Inspired by:** "Put-That-There" (Richard Bolt, MIT, 1980) za glas + pokazivanje; Plan 9 plumber (Bell Labs, 1992); ARexx (William Hawes, Amiga, 1987; u AmigaOS 2.0 1990); Apple Automator (Mac OS X, 2005) i Shortcuts (iOS, 2018); generativni UI u alatima za AI (2024-2025); Microsoft Office 2000 personalizovani meniji kao primer šta NE raditi.

**Srpski ugao:** traka "Šta želiš da uradiš?" razume srpski sa padežima ("pošalji Marku", "slike od juče"), ćirilicu i latinicu; glasovne komande prvo na srpskom, ne posle engleskog.

---

## 3. Fajl i aplikacija kao jedan objekat, i "uređivanje unutar fajla"

Neo ne briše razliku fajl/program, ali je **sklanja sa puta**: korisnik radi sa **stvarima** (slika, pesma, pismo), a program je alat koji se pojavi kad zatreba.

| Ideja | Kako u Neu | Inspired by |
|---|---|---|
| **Uđi u fajl** | Dupli klik ili tap na sliku, video ili tekst u Kabinetu (ili u Sobi) otvara **brzo uređivanje na licu mesta**: traka sa 5-7 radnji (iseci, okreni, skrati, promeni naslov). Kod je iz NeoPhoto/NeoFilm/Quill biblioteka, nije nov program. *Otvori ceo program* je jedno dugme | OLE 2 uređivanje u mestu (Microsoft, Windows, 1993); OpenDoc (Apple, Mac, 1994-1997); Amiga datatypes (AmigaOS 3.0, 1992) |
| **Fajl zna šta je** | Atributi i upiti (ko, kad, za koji zadatak) u Find-u | BeOS atributi i upiti (Be Inc., 1996-1998) |
| **Dokument u središtu** | Novi dokument se pravi iz Kabineta (*Novo › Pismo*), ne "otvori program pa Novo" | Xerox Star (1981) |
| **Glagoli na objektu** | Desni klik daje glagole koje objekat zna ("pošalji", "prevedi", "smanji"), bez obzira koji program to radi | Plan 9 plumber; Smart Drop (Neo) |

---

## 4. Zadatak kao osnovni objekat: DreamCatcher kao početak i kraj

**Zadatak** = čvor tipa *zadatak* u DreamCatcher-u koji drži: fajlove, otvorene prozore (preko snimanja stanja 697), kartice pregledača, beleške, rok u Rokovniku, i istoriju šta je urađeno.

| Trenutak | Šta se dešava |
|---|---|
| **Početak** | U DreamCatcher-u: ideja › *Napravi zadatak*. Ili traka "Šta želiš da uradiš?" predloži zadatak |
| **Rad** | *Otvori zadatak* vrati sve prozore i fajlove tačno gde su bili. Sve što sačuvaš dok je zadatak aktivan automatski mu pripada. Traka pokazuje ime zadatka |
| **Prekid** | *Odloži zadatak*: snimi stanje, očisti sto. Drugi zadatak se otvara na čistom stolu |
| **Kraj** | *Završi*: DreamCatcher pravi kratak izveštaj (šta je napravljeno, koji fajlovi), arhivira radni sto zadatka, čvor ide u *Gotovo* |

| Sloj | Kako se vidi |
|---|---|
| GUI | Zadaci kao pločice na Traci; Win+Tab prikazuje zadatke, ne prozore |
| **Neo DOS** | `TASK NEW "Spot za pesmu"`, `TASK OPEN`, `TASK ADD slika.png`, `TASK PARK`, `TASK DONE`, `TASK LIST` |
| **Neo BASIC** | `TASK` objekat, `ON TASK OPEN DO …`, `FOR EACH FILE IN TASK` (npr. skripta koja na kraju zadatka sve slike pretvori u PDF) |
| SDK | Program prijavi šta ume da sačuva i vrati (`task.save_state`, `task.restore_state`) |

**Inspired by:** KDE Plasma Activities (KDE, Linux, 2008); Microsoft Task Gallery (Microsoft Research, Windows, 2000); Mac Spaces (Apple, Mac OS X 10.5, 2007); Arc browser Spaces (The Browser Company, 2022); Lotus Agenda (Lotus, DOS, 1988) za stvari koje same nalaze mesto.

**Srpski ugao:** šablon zadataka *Za školu* (referat, prezentacija), *Za papirologiju* (zvanično pismo iz 760-765, skenirani dokumenti, rok), *Slava* (lista gostiju, recepti, budžet), *Za muziku* (pesma, omot, spot).

### 4.1 Demo poslovi (primeri)

| # | Posao | Kako izgleda |
|---|---|---|
| D1 | **Spot za pesmu** (vlasnikovu) | DreamCatcher: zadatak "Spot". Iz Gramofona prevučeš pesmu, iz foldera omot ploče. U NeoFilm-u *uđeš u snimak*, pokažeš mišem mesto i kažeš "seci ovde". Kraj: izvoz MP4, zadatak gotov, izveštaj |
| D2 | **Referat o Tesli** (škola) | Zadatak iz šablona. Pitaj Neo (offline) predloži plan, DreamCatcher ga pretvori u kostur u Quill-u. Slike *uđeš i iseci* na licu mesta. Kraj: PDF i pošalji nastavniku |
| D3 | **Slike sa puta** | Traka: "smanji ove slike na pola i pošalji Marku". Neo pokaže plan (14 slika, 48 MB › 9 MB, Pismo, primalac Marko), ti klikneš *Uradi*, posle *Poništi* radi |
| D4 | **Dečja priča** (Dečja soba) | Krupni čvorovi i nalepnice, glasom "dodaj mačku ovde", štampa |

---

## 5. Eksperimentalni 3D / 2.5D Neo GUI

### 5.1 Tri moda radnog stola

| Mod | Opis | Za šta je dobar | Verzija |
|---|---|---|---|
| **Ravno (2D)** | Današnji Neo sto | Rad, preciznost, tekst. **Podrazumevan** | 1.0 |
| **Soba (2.5D, izometrijski)** | Radna soba gledana odozgo-ukoso: fajlovi su predmeti na stolu i policama. Dokument = sveska čija debljina prati veličinu; slika = ram; muzika = **ploča** (vinil, sa omotom); video = filmska rolna ili kaseta; folder = kutija ili fioka; zadatak = sto za sebe. Zum iz Sobe nazad u Ravno je jedan taster | Pregled, orijentacija, "gde mi je šta", deca, prezentacija | 1.1, eksperiment |
| **Prostor (3D)** | Prozori i predmeti u 3D prostoru, kamera se kreće; isti mod u VR (663-667) | Gledanje, igra, VR, pokazivanje | 1.2 |

Pravilo mešanja **2D/3D**: prozor u kome radiš je uvek **ravan i oštar** (tekst u 3D se loše čita); 3D je samo okolina, prelaz i pregled. Kad klikneš predmet u Sobi, on "izleti" u običan 2D prozor.

**Inspired by:** SGI fsn File System Navigator (SGI, IRIX, 1992); Xerox PARC Cone Trees (1991); Microsoft Data Mountain (Microsoft Research, 1998); Sun Project Looking Glass (Java, 2003-2004); BumpTop (Anand Agarawala, Windows/Mac, 2006-2009); Compiz kocka (Linux, 2006); Apple visionOS (2024); Magic Cap soba (General Magic, 1994); izometrija Amige: Populous (Bullfrog, 1989), Cadaver (Bitmap Brothers, 1990), Syndicate (Bullfrog, 1993); Knight Lore Filmation (Ultimate, ZX Spectrum, 1984); RoboCop 3 ispunjeni poligoni (Digital Image Design/Ocean, Amiga, 1991-1992); Virtuality 1000CS (W Industries, Amiga 3000 + dva TMS34020 akceleratora, 1991). Upozorenje iz istorije: Microsoft Bob (1995), soba koja je smetala radu.

**Srpski ugao:** tema Sobe **"Soba iz '85"**: jugoslovenski stan 80-ih, Galaksija na stolu (1983), kasetofon, tepih sa pirotskim motivom, kalendar sa Jugom. Druga tema: **čitaonica** u duhu Narodne biblioteke. Muzika kao vinil prirodno nosi tvoje omote ploča.

### 5.2 Koliko to može tvoj računar (Threadripper PRO 3945WX, 64 GB, Arc B580 12 GB)

Bitno: Neo danas **nema GPU drajver** (klasa 0, crta procesor preko UEFI framebuffera). Drajver za Arc je korak 634.

| Šta | Danas (klasa 0, crta CPU, 24 niti) | Sa drajverom za Arc B580 (klasa 3) |
|---|---|---|
| Ravno 2D | Već radi | Glatko, efekti Puno |
| **Soba 2.5D**, 1920x1080 | **Da, 60 fps** uz unapred iscrtane predmete (sprajtove) i crtanje samo promenjenih delova. Procena: nekoliko procenata CPU-a | Trivijalno, i u 4K |
| Prostor 3D, jednostavan (stotine predmeta, teksture, bez senki) | **Moguće, ~30-60 fps** sa softverskim rasterizerom raspoređenim na 24 niti (procena, nije mereno; poređenje: Mesa llvmpipe) | 4K 120 Hz bez problema |
| Prostor 3D, lep (senke, odsjaj, staklo) | Ne, presporo | Da, B580 je klasa savremenih srednjih kartica |
| VR | Ne | Da, uz OpenXR/Monado (663) |

| Ostali ciljevi | Soba 2.5D | Prostor 3D |
|---|---|---|
| Zen 2 / Intel 10. gen sa ugrađenom grafikom (klasa 1, 649) | Da, glatko | Da, jednostavan, 1080p |
| Raspberry Pi 5 (V3D 7) | Da | Jednostavan, 720p (netestirano, nema ARM testera) |
| Stari PC bez drajvera | Da, CPU | Ne |

**Zaključak:** 2.5D Soba je pravi eksperiment za sada: radi na tvom PC-u već na framebufferu, radi na svim NBPOS ciljevima, i ne čeka GPU drajver.

### 5.3 Texeli i vokseli: da li ubrzavaju 2.5D?

| Tehnika | Šta je | Za Neo |
|---|---|---|
| **Texel / atlas sprajtova (impostori)** | Predmet se iscrta jednom (iz 4-8 uglova) u teksturu, posle se samo kopira | **Najveće ubrzanje za Sobu.** Ikone i predmeti su gotove sličice u atlasu, CPU samo slaže i sortira po dubini. Ovo je put za klasu 0 |
| **Voxel Space (visinska mapa)** | Teren iz mape visina i boja, crta se kolonama | Odlično za **teren u igrama** (svemirski brod iznad planete, Atomi u 3D) na CPU-u; nije potrebno za ikone |
| **Pravi vokseli (3D mreža kockica)** | Svet od kockica, lako se menja | Odlično za **editor nivoa** (Atomi, Arena): korisnik slaže kockice. Za sto previše |
| **Dirty rectangles** | Crta se samo ono što se promenilo | Obavezno uz sve gore, kao na Amigi |

Odgovor: **da, ali texel atlas (impostori) je glavni dobitak za sto, vokseli su za igre i editore nivoa.**

**Inspired by:** Voxel Space (NovaLogic, Comanche, DOS, 1992); Filmation (Ultimate, 1984); MagicaVoxel (ephtracy, 2013) za editor; impostori u igrama (2000-te).

### 5.4 Prostorni i pseudo-3D zvuk

Slažem se: zvuk se premalo koristi, a mnogo pomaže orijentaciji i nije naporan za oči.

| Ideja | Kako radi | Podrazumevano |
|---|---|---|
| **Zvuk prati mesto** | Obaveštenje se čuje sa strane ekrana na kojoj je prozor (levo/desno, blago); u Sobi i daljina | Da, u profilu Mirno, tiho |
| **Earcon po vrsti** | Kratak zvučni znak: dokument šušti, slika "škljocne", muzika kratko pucketanje ploče, folder drvo | Da (već deo tema zvuka 600-611) |
| **Sonar** | "Gde je…?" u Find-u: tih ping dolazi iz pravca predmeta u Sobi, jači kako se mišem približavaš | Uključuje se po želji |
| **Zvučni tok zadatka** | Kraj dugog posla (izvoz, kopiranje) ima zvuk koji raste dok traje | Da, tiho |
| **Pristupačnost** | Za slabovide: Soba se može "obići" zvukom i tastaturom, svaki predmet kaže ime iz svog pravca | Uključeno u ACCESS (150-154) |
| **Igre i VR** | Pun HRTF 3D zvuk na slušalicama | U igrama |

**Najbolja kombinacija za rad (preporuka):** **2D za rad + 2.5D Soba za pregled (jedan taster) + tih prostorni zvuk svuda.** Puni 3D samo za gledanje, igru i VR. Tako se dobija orijentacija bez zamaranja očiju i bez gubitka preciznosti.

**Inspired by:** SonicFinder (William Gaver, Apple Macintosh, 1989); earcons (Meera Blattner i saradnici, 1989); Amiga Paula stereo kanali (Commodore, 1985); Aureal A3D (PC, 1997); Microsoft Soundscape (2018, otvoren kod 2023); OpenAL Soft (LGPL, Linux/Windows, 2009-danas) i Steam Audio (Valve, Apache 2.0 od 2024).

**Srpski ugao:** set zvukova *Kafana i kolo*: obaveštenja kao tamburica iz pravca prozora; u Sobi iz '85 kasetofon svira iz ugla sobe; *Pitaj Neo* govori srpski iz smera Dijane na stolu.

---

## 6. Biblioteke za developere (SDK)

Imena po tvom predlogu, sa `neo-` predznakom kao ostale biblioteke; tvoja kratka imena ostaju kao aliasi (kao Amiga imena).

| Biblioteka | Alias | Šta daje | Na čemu stoji |
|---|---|---|---|
| **neo-25dgui.library** | `25dgui.library` | Izometrijska mreža, sprajtovi i atlas (impostori), sortiranje po dubini, dirty rects, klik na predmet, Voxel Space teren | neo-rtg.library; radi na klasi 0 |
| **neo-3dgui.library** | `3dgui.library` | Scena, kamera, mreže, teksture, svetlo; prozor kao ravan u 3D; softverski rasterizer (više niti) + Vulkan preko Mese kad postoji drajver; OpenXR most za VR | neo-rtg.library; Warp3D/MiniGL aliasi (581) |
| **neo-3dsound.library** | `3dsound.library` | Zvuk na poziciji (x, y, z), daljina, HRTF na slušalicama, earconi, sonar | neo-ahi.library; OpenAL Soft ili sopstveni |

| Sloj | Primer |
|---|---|
| Neo BASIC | `SCENE`, `OBJECT 1 LOAD "brod.obj"`, `CAMERA 0,5,-10`, `ISO MAP 1`, `SOUND 3 AT x,y,z`, `VOXEL TERRAIN` (nastavak B42/B43 SPRITE/LAYER/TILE) |
| Neo DOS | `LOOK DESK FLAT / ROOM / SPACE`, `SOUND SPATIAL ON` |

Napomena: prave deljene `.library` dolaze posle Genode-a (odluka BOOPSI/LIBS: C sada, B posle Genode-a, D za 1.1). Do tada su ovo moduli unutar Neo Kit-a sa istim API-jem, pa se programi ne menjaju kad postanu prave biblioteke.

**Srpski ugao:** prvi primer u SDK-u je **3D Galaksija** koja se okreće (model računara iz 1983) i izometrijska *Soba iz '85*; dokumentacija SR i EN od prvog dana.

---

## 7. Igre koje pokazuju motor i GUI

Sve su **originalne** igre (bez tuđih imena, slika, muzike i nivoa), na policama postojeće Arkade. Svaka ima: igrač protiv računara, kooperacija protiv računara, igrač protiv igrača preko LAN-a, školski mod (preko Neo School, 743-747), i **editor nivoa** koji je deo same igre.

| Radno ime | Inspired by | Šta je | 2D › 2.5D › 3D › VR | Srpski ugao |
|---|---|---|---|---|
| **Atomi** (nova originalna igra) | Atomix (Thalion, Amiga/Atari ST, 1990); KAtomic (KDE, GPL, Linux) | Klizi atome dok ne složiš molekul | 2D tabla › izometrijska › 3D molekul u kocki od voksela › VR "laboratorija" | Nivoi za hemiju u školi sa srpskim nazivima; paket *Laboratorija Pavla Savića* |
| **Kristal: Dragulji** (mod postojećeg **Kristala**, ne nova igra) | Columns (Sega, 1990); Bejeweled (PopCap, 2001) | Pored heksagonalnih blokova, mod spajanja dragulja i editor nivoa | 2D › 2.5D heks tabla › 3D toranj | Dragulji kao motivi sa pirotskog ćilima; muzika iz Gramofona |
| **Arena 22** (nova originalna igra) | Trex Warrior: 22nd Century Gladiator (Thalion, Amiga/Atari ST, 1991) | Kratka arena: tvoje vozilo protiv dronova, polja za skok/štit, kupovina oružja između dana. **Showcase koji korisnici modduju** (nova arena, dron, oružje kao tekst fajl) | 2.5D izometrijski › 3D › VR | Arena u Beogradu 2126, u Beogradu na vodi (puna igra: Ušće, Terazije, Pula, Rim, Viminacijum), uništiva u borbi; dronovi "Vrapci" |
| **Orbita** (nova originalna igra) | Elite (Acornsoft, BBC Micro, 1984); Frontier: Elite II (1993); Frontier: First Encounters (1995); Oolite (GPL, 2004) | Mali svemirski demo: jedan sistem, jedan brod, njutnovski let, pristajanje na stanicu, trgovina sa 5 roba. Korisnik dodaje sisteme i brodove | Vektorski 3D sa teksturama, Voxel Space za sletanje › VR kokpit | Sistem *Milanković*, stanice *Tesla* i *Pupin*, brod *Galeb* (po G-2 Galebu) |

**Važno za Orbitu i JJFFE:** JJFFE je rekonstrukcija **originalnog** DOS izvršnog fajla Frontier: First Encounters; i novi Amiga 68K port (novembar 2026) zahteva originalne podatke igre i nije zvaničan. Neo **ne može da isporuči** igru zasnovanu na JJFFE. Predlog: **sopstveni motor** na neo-3dgui.library, a za ljubitelje Oolite (GPL) u Linux kutiji i *Donesi svoje fajlove* stranica (kao za OpenXcom) za one koji imaju original.

Redosled po težini: Kristal mod (najlakši, igra postoji) › Atomi › Arena 22 › Orbita.

---

## 8. Koraci (rezervisani 16. decembra 2026)

| Korak | Šta | Verzija | Procena |
|---|---|---|---|
| 789 | Prefs čvorišta: 8 pločica, laki izbori, *Više…* u mestu, Napredno kao mod, *Vrati* 10 s, Neo DOS ekvivalent uz svako podešavanje, sinonimi u pretrazi (nadogradnja 699) | 1.0 | 1,5 č-m |
| 790 | Pravilo menija: jedan nivo podmenija, najviše 7 stavki, "Podešavanja…" vodi u čvorište, `PREFS izgled/tema` duboki linkovi | 1.0 | 0,5 č-m |
| 791 | **Zadatak** u DreamCatcher-u: otvori/odloži/završi, stanje prozora (697), Traka i Win+Tab po zadacima, `TASK` u Neo DOS-u, `TASK` u Neo BASIC-u | 1.1 | 3 č-m |
| 792 | Traka **"Šta želiš da uradiš?"**: rečnik glagola SR/EN, plan pre izvršenja, Poništi; kasnije uz Pitaj Neo (668-672) | 1.1 (pravila), 1.2 (Pitaj Neo) | 2 č-m |
| 793 | **Uđi u fajl**: brzo uređivanje slike, videa i teksta u Kabinetu iz NeoPhoto/NeoFilm/Quill koda | 1.1 | 2,5 č-m |
| 794 | Multimodalno "ovo/ovde": glas + pokazivač/prst | 1.2 | 1,5 č-m |
| 795 | Ambijentalni okidači (vreme, baterija, uređaj) i *Fokus* po zadatku, sve isključeno dok korisnik ne uključi | 1.1 | 1 č-m |
| 796 | **neo-25dgui.library** (izometrija, atlas, dirty rects, Voxel Space); prebačeno u 1.0, prvi deo kodiran 25. dec. 2026 (`user/neo-25dgui`) | 1.1 | 2,5 č-m |
| 797 | **neo-3dsound.library** + prostorni zvuk na stolu, earconi, sonar; prebačeno na kraj 1.0, prvi deo kodiran 25. dec. 2026 za Arenu 22 (`user/neo-3dsound`, `GAMESOUND`) | 1.1 | 2 č-m |
| 798 | **Soba 2.5D** mod radnog stola (predmeti po vrsti fajla, Soba iz '85) | 1.1, eksperiment | 3 č-m |
| 799 | **neo-3dgui.library** (softverski rasterizer, Vulkan preko Mese, OpenXR most) | 1.2 | 4 č-m |
| 800 | **Prostor 3D** mod radnog stola, isti u VR-u | 1.2 | 3 č-m |
| 801 | Kristal: mod Dragulji + editor nivoa | 1.1 | 1 č-m |
| 802 | Atomi (2D/2.5D + editor), 3D/VR kasnije | 1.1 / 1.2 | 2,5 č-m |
| 803 | Arena 22 (2.5D, mod fajlovi, LAN) | 1.2 | 3 č-m |
| 804 | Orbita (mali svemirski demo, sopstveni motor) | 1.2 | 4 č-m |
| 805 | Demo poslovi D1-D4 + HTML demo i video (po pravilu renderovanja, na milestone-u) | uz 791-798 | 1 č-m |

Ukupno ~38 č-m: **1.0 = 2 č-m** (789-790), **1.1 ≈ 20,5 č-m** (sa 805), **1.2 ≈ 15,5 č-m**. Napomena o veličini u ROADMAP-1.0 i lista planiranih updatea su dopunjene ovim brojevima.

Svaka funkcija dobija ikonu ili mesto u start meniju i stavku u pull-down meniju (npr. *Prikaz › Soba*, *Datoteka › Novi zadatak*), docs SR+EN, "Inspired by" i demo.

---

## 9. Odluke (prihvaćene kako su predložene, 16. decembra 2026)

| # | Pitanje | Odluka |
|---|---|---|
| O1 | Čvorišta: 8 kako je predloženo? | Da |
| O2 | Advanced Prefs kao prekidač u istom prozoru umesto drugog prozora? | Da (menja opis 699) |
| O3 | Zadatak u 1.1 ili ranije? | 1.1, jer zavisi od DreamCatcher-a i snimanja stanja |
| O4 | Soba 2.5D kao eksperiment u 1.1, 3D u 1.2? | Da |
| O5 | Imena igara (Atomi, Kristal: Dragulji, Arena 22, Orbita) | Radna imena, menjaj slobodno |
| O6 | Imena biblioteka: `neo-3dgui`, `neo-25dgui`, `neo-3dsound` + tvoja kratka kao alias? | Da |

Izvori provereni: [Trex Warrior (Wikipedia)](https://en.wikipedia.org/wiki/Trex_Warrior), [Virtuality (Wikipedia)](https://en.wikipedia.org/wiki/Virtuality_(product)), [FFE na Amigi 68K (Generation Amiga, nov 2026)](https://www.generationamiga.com/2026/11/01/frontier-first-encounters-finally-arrives-on-amiga-68k-31-years-after-its-pc-debut/).
