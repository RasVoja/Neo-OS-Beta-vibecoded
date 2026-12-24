# Sto koji nije ravan: Soba 2.5D u promociji i kako se crta (koraci 1248 do 1259)

[English](DESK-25D.md)

Vlasnik je odobrio (24. decembar 2026, *„Sve navedeno”*) da Sobu 2.5D (koraci 796 i 798, [TASK-3D.sr.md](TASK-3D.sr.md)) koristimo za promociju drugačijeg radnog stola i drugačijeg načina rada, povezano sa funkcijama koje Neo već planira. Iste noći je pitao kako da se prikaz 2.5D crta brzo na svakom PC-ju (OpenGL gde postoji, Vulkan na jakim karticama, multimedijalne ekstenzije procesora), da li sve u OS-u može da prelazi između 2D i 2.5D i da li sve može da se vidi kao objekat. Ova strana odgovara na oba. Odgovore je usvojio kao korake 1255 do 1258 (*„Da, kao usvojene korake”*). **Samo dokumentacija, ništa nije kodirano.**

Soba je prešla u 1.0 (vlasnik, 24. decembar 2026): 796 i 798 dolaze kao prva runda posle 5 %, sa ISO-om za test; demoi i napredni delovi (797, 801, 802, 805, deo 828 za 2.5D) na kraj 1.0. Koraci ispod prate taj redosled. Soba čuva svoje pravilo: **radni sto je podrazumevano 2D, a prozor u kom radiš uvek ostaje ravan.**

## 1. Četiri poruke za promociju

| # | Poruka (SR) | Message (EN) | Šta se prikazuje | Koraci |
| --- | --- | --- | --- | --- |
| 1 | **Sto koji nije ravan.** Soba 2.5D: programi i fajlovi kao predmeti u prostoru, a tvoji Zadaci i Mozak u istoj sobi | **A desk that is not flat.** The 2.5D Room: programs and files as objects in a space, with your Tasks and the Brain in the same room | Soba iz '85 (Galaksija na stolu, pirotski ćilim), sto zadatka, polica Mozga | 798, 791, 816, 1248 |
| 2 | **Radi, ne traži pažnju.** Tih prostorni zvuk, ništa ne treperi, profil zvuka za svaki način rada | **It works, it does not ask for attention.** Quiet spatial sound, nothing that blinks, a sound profile for each way of working | obaveštenje dolazi tiho sa strane svog predmeta; *Mirno* utiša sobu | 797, 1225, 1249 |
| 3 | **Sve na dohvat ruke.** Sto 2.5D sa istim tasterima kao 2D, pretraga Win+Space i brze radnje | **Everything at hand.** The 2.5D desk with the same keys as the 2D one, Win+Space search and quick actions | Win+Space, kucaš *račun*, soba se okrene ka fascikli i osvetli je | 921, 1234, 1235, 1250 |
| 4 | **Jedan sto, dva pogleda.** 2D za brz rad, 2.5D za pregled, isti podaci | **One desk, two views.** 2D for quick work, 2.5D for a look over everything, the same data | jedan taster, isti fajlovi prelaze iz Ravnog u Sobu i nazad | 798, 1251 |

**Slogan (PREDLOG, čeka odobrenje vlasnika):** *„Sto koji ti pomaže da vidiš svoj posao, a ne da juriš za njim.”* / *"A desk that helps you see your work, not chase it."* Kraća srpska varijanta (takođe predlog): *„Posao na pogled, ne u poteri.”*

**Već usvojene parole, gde se uklapaju:** tri promo parole po redu (*Retro izgled, lokalni mozak.* / *Asistent radi na tvom računaru. Offline.*, stiže u 1.2 / *Retro, ali spreman za budućnost.*) zatvaraju video; *OS koji raste sa tobom.* / *An OS that grows with you.* ide uz poruku 4 (počneš u Ravnom, otvoriš Sobu kad poželiš); *Lako na vrhu, snaga ispod* objašnjava dva reda svakog koraka ispod. Bez poređenja koja imenuju druge proizvode i bez superlativa o njima.

**Skica koncepta (24. decembar 2026):** animirana skica Sobe od 32 sekunde (SR i EN) iz [video/room-25d-sketch.html](video/room-25d-sketch.html) (otvori sa `#sr` ili `#en`); to je skica, ne video iz koraka 1252.

**Glavna slika (preporuka):** sto 2.5D je glavna slika promo videa i demoa: prvi kadar, plakat i slike za mreže. Soba iz '85 je srpski ugao koji niko drugi nema: jugoslovenski stan iz 1985. sa Galaksijom na stolu, pirotskim ćilimom, pločom za Gramofon, filmskom rolnom za NeoFilm i Dijanom koja spava na ćilimu.

## 2. Koraci 1248 do 1254: funkcije koje promovišemo i promo materijal

Svaki korak ima ulaz u GUI-ju sa grafičkim izlazom, Neo DOS komandu i Neo BASIC naredbu, i red za krajnjeg i za naprednog korisnika.

| Korak | Šta | DOS / GUI / BASIC | Inspired by (izvor, platforma, godina) | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| 1248 | **Zadaci i Mozak u istoj sobi**: svaki Zadatak (791) je svoj sto u Sobi sa svojim fajlovima, prozorima i beleškama; polica Mozga (816) na zidu pokazuje šta pripada zadatku (beleške, srodni fajlovi, sledeći korak); tabla DreamCatcher-a visi kao pluta i otvara se klikom | `ROOM TASK <ime>`, `ROOM SHELF BRAIN ON/OFF` / Soba › *Zadaci*, desni klik na policu › *Šta je ovo?* / `ROOM TASK "Škola"` | Rooms (Austin Henderson i Stuart Card, Xerox PARC, 1986); KDE Plasma Activities (Linux, 2008); Data Mountain (Microsoft Research, 1998) | 1.1 (uz 791 i 816) | 1,5 č-m |
| 1249 | **Mirna soba: tih prostorni zvuk, ništa ne treperi**: zvuci dolaze tiho sa strane svog predmeta (797); četiri profila zvuka po načinu rada: *Rad* (samo greške i završeni poslovi), *Fokus* (tišina, prekidač *Mirno* 1225), *Pregled* (meki zvučni znaci dok prolaziš pored predmeta), *Igra* (sve); ništa ne trepće, pažnja je meko svetlo na predmetu, nikad skakanje; CI provera *Bez treperenja* pada za svaki element Sobe koji trepne više od tri puta u sekundi | `ROOM SOUND WORK/FOCUS/REVIEW/PLAY` (SR `SOBA ZVUK RAD/FOKUS/PREGLED/IGRA`), `ROOM MOTION CALM` / Brzi panel › *Zvuk Sobe*, Podešavanja › Soba / `ROOMSOUND "work"` | Calm Technology (Mark Weiser i John Seely Brown, Xerox PARC, 1995); SonicFinder (Apple Macintosh, 1989); WCAG 2.0 pravilo tri bljeska (W3C, 2008) | 1.0 (kraj, uz 797) | 1 č-m |
| 1250 | **Sve na dohvat ruke: isti tasteri u 2D i 2.5D**: svaki taster ravnog stola radi isto u Sobi (strelice između predmeta, Enter otvara, Delete u Kantu, Win+Space pretraga okreće sobu ka predmetu i osvetli ga); desni klik na predmet daje iste brze radnje (1235) i *Pošalji u…* (1234); CI provera *Isti tasteri* poredi tabele tastera Ravnog i Sobe | `ROOM KEYS CHECK`, `ROOM FIND <reči>` / Win+Space, desni klik na predmet / `ROOMFIND "račun"` | Quicksilver (Blacktree, Mac OS X, 2003); upravljanje Workbench-om tastaturom (Commodore, AmigaOS 2.0, 1990) | 1.0 (uz 798) | 1 č-m |
| 1251 | **Jedan sto, dva pogleda**: Ravno i Soba su dva pogleda nad istim podacima Ormara: pomeriš, označiš ili obrišeš u jednom, drugi to pokaže; položaji u Sobi se čuvaju u `ENVARC:room/`; *Pregled dana* otvara Sobu sa osvetljenim današnjim predmetima (Vremeplov i Mozak znaju šta se promenilo) | `LOOK DESK FLAT/ROOM`, `ROOM REVIEW TODAY` / Prikaz › Sto › *Ravno*, *Soba*, *Pregled dana* / `LOOK "desk room"`, `ROOMREVIEW` | Model-View-Controller (Trygve Reenskaug, Smalltalk-80, Xerox PARC, 1979); Finder prikaz ikona i liste (Apple, Macintosh, 1984) | 1.0 (uz 798) | 1 č-m |
| 1252 | **Promo video *Sto koji nije ravan*** (SR i EN, 60 do 90 s, engleski video sa engleskim slikama): četiri scene za četiri poruke, Soba iz '85 kao prvi kadar, tri promo parole i završna kartica sa kanalima; renderuje se na GUI prekretnici Sobe (pravilo renderovanja) | — / — / — (video) | Boing Ball demo (Commodore Amiga, 1984) | 1.0 (prekretnica Sobe) | 0,5 č-m |
| 1253 | **HTML demo *Soba*** (SR i EN): šetnja kroz sobu, sto zadatka, Win+Space, prelaz Ravno i Soba, profili zvuka; označen kao *planirano* dok 798 ne radi | — / demo strana / — | SGI fsn demo (IRIX, 1992) | 1.0 (prekretnica Sobe) | 0,5 č-m |
| 1254 | **Promo paket**: strana brošure, plakat, četiri slike za mreže (po jedna za svaku poruku), odeljak u README-u *Sto koji nije ravan* kad slogan bude odobren; svaki deo nosi linkove kanala | — / — / — | | 1.0 (prekretnica Sobe) | 0,25 č-m |
| | **Koraci 1248 do 1254** | | | | **5,75 č-m**: 1.0 = 4,25 (1249 do 1254); 1.1 = 1,5 (1248) |

**Za krajnjeg korisnika i za naprednog korisnika:**

| Korak | Krajnji korisnik (na vrhu) | Napredni korisnik (ispod) |
| --- | --- | --- |
| 1248 | Uđe u zadatak i vidi sve za njega | Šta polica pokazuje je lista pravila u Mozgu, čitljiva i izmenljiva; `ROOM TASK` u skriptama |
| 1249 | Soba je tiha i ništa ne trepće | Četiri profila, zvuk i strana svakog događaja se menjaju, `ENVARC:room/sound.prefs` |
| 1250 | Isti tasteri rade svuda | Tabela tastera kao tekstualni fajl; provera *Isti tasteri* u CI |
| 1251 | Jedan taster između dva pogleda | Položaji, raspored i pravila *Pregleda* kao fajlovi u `ENVARC:room/`, `ROOM REVIEW` sa datumom |
| 1252 do 1254 | Vidi Sobu za jedan minut | Scenario, spisak kadrova i izvor demoa u repozitorijumu |

## 3. Odgovori na pitanja vlasnika (24. decembar 2026)

### 3.1 Brza slika 2.5D na svakom PC-ju, bez velike cene

Jedna biblioteka, `neo-25dgui.library` (796), sa **tri pozadine nad istim atlasom sprajtova** (impostori: svaki predmet se nacrta jednom kao slika, posle se samo pomera i slaže):

| Klasa GPU | Kako crta | Šta dobijamo |
| --- | --- | --- |
| 0 (bez drajvera, framebuffer) | softver uz SIMD: SSE2 kao osnova i AVX2 kad ga procesor ima na x86_64, NEON na ARM-u; kopiranje, providnost, skaliranje i redosled po dubini, a ponovo se crtaju samo delovi koji su se promenili | glatko na svakom PC-ju; najveći dobitak za najmanje rada |
| 1 i 2 | OpenGL ES 3 kroz Mesa: jedan teksturisan četvorougao po predmetu, svi u jednom pozivu (instancing) | procesor gotovo ništa ne radi, štedi bateriju |
| 3 | Vulkan prvo **kroz Zink** (OpenGL preko Vulkana, deo Mesa); sopstvena tanka Vulkan putanja samo ako merenja pokažu da vredi | Vulkan bez pisanja drugog renderera |

Iskreno stanje: Neo danas nema 3D GPU drajver; OpenGL i Vulkan stižu sa Mesa u domenu drajvera (Genode, Linux kao domen drajvera). Do tada je SIMD putanja cela Soba, zato ide prva. Bez praćenja zraka za 2.5D; to ostaje uz 838 za 3D.

### 3.2 Može li sve da prelazi između 2D i 2.5D?

Može, ali pomaže samo u **kontejnerima**, mestima gde gledaš preko mnogo stvari: radni sto, fascikle u Ormaru, Zadatak, polica Riznice, Arkada i Arkadna sala, biblioteka Gramofona, Album, Pomoć i Biblioteka znanja (oko 8 do 10 mesta). U tekstu, formularima, podešavanjima, Neo DOS-u i svakom prozoru u kom uređuješ, prelaz bi samo smetao: sporije, teže za pristupačnost, ništa ne dodaje. Prelaz traje oko 250 ms i isključen je uz *Mirno* (1225) i smanjeno kretanje (922).

### 3.3 Može li sve da se vidi kao objekat?

Tehnički da: datatype ume sam sebe da nacrta (828), a nepoznat tip dobija običnu kutiju sa svojom ikonom. Ali ne bi trebalo sve: 10 000 fajlova postaju kutije po grupama, a apstraktne stvari (podešavanja, mreža, spisak procesa) ostaju liste. **Pravilo: objekat za ono što poseduješ i skupljaš, ravno za ono što uređuješ.**

## 4. Koraci 1255 do 1259: kako se Soba crta, gde se koristi i 3D na GPU-u

| Korak | Šta | DOS / GUI / BASIC | Inspired by (izvor, platforma, godina) | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| 1255 | **SIMD putanja `neo-25dgui.library`**: kopiranje sprajtova, providnost, skaliranje i redosled po dubini sa SSE2 (osnova) i AVX2 (kad postoji) na x86_64, NEON na ARM-u (stub dok ARM nije testiran), bira se pri startu preko CPUID-a; samo promenjeni delovi; `BENCH ROOM` meri kadrove | `BENCH ROOM` / SysInfo › *Brzina Sobe* / `ROOMBENCH` | Amiga Blitter (Commodore, 1985); MMX (Intel, 1997); Pixman (freedesktop.org, 2007) | 1.0 (uz 796) | 1,5 č-m |
| 1256 | **GPU pozadine**: OpenGL ES 3 kroz Mesa za klase 1 i 2 (instancirani četvorouglovi), Vulkan kroz Zink za klasu 3; bira se po klasi GPU-a i spušta nadzornikom iz 838; isti atlas i API kao 1255 | `ROOM DRAW AUTO/SOFT/GL/VULKAN` / Podešavanja › Soba › *Crtanje* (pod *Stručno*) / `ROOMDRAW "auto"` | Warp3D (Amiga, 1998); Zink (Mesa, 2018) | kraj 1.0 (kad Mesa radi u domenu drajvera) | 1,5 č-m |
| 1257 | **2D i 2.5D u kontejnerima**: prekidač Prikaz › *Prikaz Sobe* u fasciklama Ormara, Zadatku, Riznici, Arkadi, biblioteci Gramofona, Albumu, Pomoći i Biblioteci znanja; nikad u prozorima za uređivanje; prelaz 250 ms, isključen uz *Mirno* i smanjeno kretanje | `VIEW ROOM/FLAT` u svakom programu / Prikaz › *Prikaz Sobe* / `VIEW "room"` | Cover Flow (Apple, iTunes 7, 2006); File System Navigator (SGI, IRIX, 1992) | kraj 1.0 (sto i Ormar), 1.1 (ostali programi) | 2 č-m |
| 1258 | **Pravilo objekata i grupe**: nepoznat tip je obična kutija sa ikonom; više od oko 200 predmeta na jednom mestu postaju kutije po grupama (tip, datum, oznaka); apstraktne stvari ostaju liste; CI provera *Objekat ili ravno* čuva pravilo | `ROOM GROUP BY TYPE/DATE/TAG` / Soba › *Grupiši po* / `ROOMGROUP "date"` | Datatypes (AmigaOS 3.0, 1992); Data Mountain (Microsoft Research, 1998) | 1.0 (uz 798) | 0,75 č-m |
| 1259 | **3D na GPU-u, kartica po kartica** (vlasnik, 24. decembar 2026): Vulkan i OpenGL kroz Mesa u Linux domenu drajvera (drugi deo 336), ovim redom: **prvo Intel Arc** (ANV sa Xe drajverom jezgra, Arc B580 test računara), pa **savremeni AMD** (RADV, RDNA 2 do 4) i **savremeni NVIDIA** (NVK sa Nova ili nouveau, Turing i noviji), pa **starije kartice** (putanja 2010 do 2020 iz 649); svaka kartica sama uključuje 1256; ovo je **most** dok ga native GPU drajveri jezgra 1267 do 1269 ne zamene kartica po kartica (vlasnik, 24. decembar 2026) | `GFX 3D` (koja kartica, koji drajver, verzija Vulkana) / SysInfo › *Grafika* › *3D* / `GFX3D$` | Picasso96 drajveri kartica jedan po jedan (Amiga, 1996); Mesa (Brian Paul, 1993) | 1.0 (Arc), kraj 1.0 ili 1.1 (AMD, NVIDIA, starije; uz 634, 649, 661) | oko 6 č-m za Arc; AMD i NVIDIA se broje u 634, 649, 661 |
| | **Koraci 1255 do 1259** | | | | **11,75 č-m**: 1.0 = 10,75; 1.1 = 1 (pola 1257) |

**Redosled (vlasnik, 24. decembar 2026):** 1255 (SIMD) je prioritet u 1.0 i dolazi sa prvom rundom Sobe; 1256 (GL, Vulkan) se uključuje tek kad postoji 3D drajver iz 1259. Prvo Intel Arc, jer je to kartica test računara vlasnika; zatim savremeni AMD i NVIDIA, starije kartice na kraju.

| Korak | Krajnji korisnik (na vrhu) | Napredni korisnik (ispod) |
| --- | --- | --- |
| 1255 | Soba je glatka i na starom PC-ju | `BENCH ROOM`, SIMD nivo prikazan u SysInfo |
| 1256 | Brže na jakoj kartici, ništa se ne podešava | Izbor pozadine, dnevnik kadrova, pravila spuštanja |
| 1257 | Jedan prekidač *Prikaz Sobe* gde pomaže | Uključeno ili isključeno po programu, dužina prelaza u `ENVARC:` |
| 1258 | Uredna soba i sa mnogo fajlova | Pravila grupa i prag kao fajl |
| 1259 | 3D radi sam na Arc-u, kasnije na AMD-u i NVIDIA-i | `GFX 3D` pokazuje karticu, drajver i verziju Vulkana |

Srpski ugao: Soba iz '85 (Galaksija, pirotski ćilim), zvučni set *Kafana i kolo* u profilu *Igra*, stolovi zadataka *Slava* i *Za papirologiju*, svi promo delovi prvo na srpskom, sa istim slikama na engleskom.
