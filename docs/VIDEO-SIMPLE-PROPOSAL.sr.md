# NeoFilm Jednostavno (Simple): jednostavan, taman video editor koji raste u profesionalni

[English](VIDEO-SIMPLE-PROPOSAL.md) · **Srpski** · Predlog od 23. decembra 2026 (radno ime *Video Elements*, vlasnik ga je istog dana preimenovao u **Simple / Jednostavno**). Samo dokumentacija, ništa nije kodirano. **Usvojeno istog dana** (*„Rezerviši korake"*): koraci **1092 do 1101** u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md)

Vlasnik je pitao (23. decembra 2026): *„Više mi se sviđa izgled Adobe Premiere Elements-a, pa i jednostavniji izgled Shotcut-a, nego Kdenlive 2026 (ili profesionalni izgled DaVinci Resolve-a). I voleo bih tamnu temu za montažu. Da li je to moguće? Koliko posla, i da li je lakše preobući Shotcut nego Kdenlive u taj izgled i lakoću rada? Kako to utiče na mogućnosti korisnika i snagu editora koji nudimo? Uzmi Premiere Elements 2023 kao uzor za izgled i mogućnosti. Ili da to bude budući Video Elements editor u 1.3? Pošto Kdenlive još nije kodiran, a moćniji je i složeniji, možda da ga pomerimo u 1.3, a sada uradimo Shotcut sa Elements izgledom? Idealno jedan video program koji raste od Elements / Normalno do pro moda. Da li se video motor može menjati kao web motor ili audio sloj?"*

## Ukratko

| Pitanje | Odgovor |
|---|---|
| Da li je moguć taman, jednostavan editor kao Elements? | **Da.** Shotcut već ima temu *Fusion Dark*, gotove rasporede i prost prozor iz tri dela (plejer, lista, vremenska linija). Pregled **Brzo** kao u Elements-u nad njim je umeren posao |
| Shotcut ili Kdenlive za preoblačenje? | **Shotcut je jasno lakši**: čist Qt 6, malo panela, bez KDE Frameworks-a, vremenska linija već u QML-u. Kdenlive ima mnogo više panela, menija i KDE delova koje treba sakriti ili prebojiti |
| Koliko posla? | Samo tema i raspored: **oko 1,5 do 2,5 č-m**. Režimi Brzo i Vođeno kao u Elements-u (tema, nekoliko malih zakrpa za Shotcut koje šaljemo autorima, čarobnjaci Neo Vodiča): **oko 6 do 8 č-m** za 1.0 i 1.1 zajedno. Nov Neo Kit prozor nad MLT-om: **oko 25 do 45 č-m** (ne sada) |
| Da li korisnik gubi snagu? | Na kraju ne. U 1.0 dobija punu snagu Shotcut-a na jedan klik (*Stručno*), što pokriva većinu kućnog, školskog i rada za kanale. Do Pro moda (Kdenlive, 1.3) čekaju: više kamera, prepoznavanje scena, maske predmeta, napredni naslovi i dublji niz efekata |
| Jedan video program od Elements-a do pro? | **Da: NeoFilm ostaje jedini video program**, sa nivoima Brzo → Vođeno → Stručno (Shotcut) i kasnije **Pro** (Kdenlive). Oba rade na istom motoru (MLT), pa projekat može da pređe naviše |
| Može li se video motor menjati kao web motor? | **Delimično.** Slojevi *ispod* editora (dekodiranje, kodiranje, obrada na GPU-u, prikaz) menjaju se kao audio sloj. Sam motor montaže (MLT) dele Shotcut i Kdenlive, pa ga ne treba menjati; projekti prelaze između editora preko OpenTimelineIO-a, a ne zamenom motora |
| Kdenlive u 1.3, Shotcut sa Jednostavnim izgledom u 1.0? | **Da, ima smisla** (tabela u odeljku 8). Smanjuje rizik 1.0, daje traženi izgled odmah, a Kdenlive se vraća kao Pro mod kad 1.0 do 1.2 budu gotovi |
| Imena (odlučeno) | **NeoFilm Jednostavno (Simple)** za jednostavan izgled, **NeoFilm Pro** za pro mod; **VideoCraft** ostaje naš video konvertor (HandBrake, *Konvertuj u…*, [APP-NAMES.sr.md](APP-NAMES.sr.md)) |

## 1. Gde smo danas

| Šta | Stanje u main-u |
|---|---|
| NeoFilm | Planiran kao **Kdenlive** pod Neo imenom ([CREATIVE-APPS.sr.md](CREATIVE-APPS.sr.md)); **nije kodiran**, čeka Linux kutiju i Flatpak (168 do 173) |
| Koraci oko Kdenlive-a | 286 do 291 (kodeci, hardversko kodiranje, proksiji, *Konvertuj u…*), 723 do 727 (izgled i podešavanje u Linux kutiji), 841 do 851 (slabosti programa, [APP-GAPS.sr.md](APP-GAPS.sr.md)); u otvorenom PR-u #287: FA-5 / 1084 (DreamCatcher tabla priče → vremenska linija) |
| VideoCraft | **Konvertor** (HandBrake + FFmpeg) iza desnog klika *Konvertuj u…* |
| Shotcut | Još se nigde ne koristi |

Dakle ništa ne bacamo: nijedan od tih koraka nije kodiran, a većina se tiče **motora** (FFmpeg, MLT, VA-API), koji Shotcut i Kdenlive dele.

## 2. Četiri editora jedan pored drugog

Proverene verzije: **Premiere Elements 2023** (Adobe, Windows i macOS, plaćen), **Shotcut 26.11** (Meltytech, GPL-3.0, novembar 2026), **Kdenlive 26.12** (KDE, GPL-3.0, decembar 2026), **DaVinci Resolve 20** (Blackmagic, besplatan i Studio). Iz zvanične dokumentacije, beleški o izdanju i snimaka ekrana; ono što nije potvrđeno označeno je *proveriti*.

### 2.1 Izgled

| | Premiere Elements 2023 | Shotcut 26.11 | Kdenlive 26.12 | DaVinci Resolve 20 |
|---|---|---|---|---|
| Prvi utisak | tri kartice **Quick / Guided / Expert**; velika dugmad dole (Dodaj medij, Naslovi, Prelazi, Efekti, Muzika, Izvoz) | jedan prozor: plejer, lista, vremenska linija; paneli se otvaraju sa trake alata | mnogo panela (korpa, monitori, efekti, svojstva, mikser); ekran dobrodošlice i nov sistem panela od 25.12 | sedam **strana** dole (Media, Cut, Edit, Fusion, Color, Fairlight, Deliver) |
| Tamna tema | tamnosiva podrazumevano | teme **Fusion Dark** i Fusion Light, zaobljeni uglovi od 26.9 | Breeze Dark i druge šeme boja | samo tamna |
| Rasporedi | stalni po režimu | gotovi: Logging, Editing, FX, Color, Audio, Player, i tvoji | gotovi: Logging, Editing, Audio, Effects, Color | jedna strana po poslu |
| Koliko se teško uči | najlakše | lako do srednje | srednje do teško | teško (strana Cut je blaža) |
| Pomoć početnicima | **Guided Edits** korak po korak u programu | opisi alata, video uputstva na mreži | ekran dobrodošlice, priručnik na mreži | knjige za obuku, strana Cut |

### 2.2 Funkcije: šta Shotcut i Kdenlive imaju i šta im fali naspram Elements-a 2023

| Funkcija Elements-a 2023 | Shotcut 26.11 | Kdenlive 26.12 | Resolve 20 | Neo plan |
|---|---|---|---|---|
| Quick režim (jedna prosta linija) | ne (raspored se može skratiti) | ne | strana Cut | **nivo Brzo** (V2) |
| Guided Edits (vođena montaža) | ne | ne | ne | **nivo Vođeno** kroz Neo Vodič (V3) |
| Instant Movie / automatska montaža po temi | ne | ne | delimično (AI alati u Studio-u) | **Brzi film** iz Albuma ili DreamCatcher-a (V4) |
| Prezentacije sa stilovima | generator prezentacije u listi | klip prezentacije | da | paket stilova (V5) |
| Pokretni naslovi, animirani slojevi | tekst filteri, Glaxnimate animacije | titler, Glaxnimate | Fusion naslovi | srpski paket naslova (V5) |
| Artistic Effects (stil poznatih slika, novo u 2023) | ne | ne | Studio efekti | lokalni, offline filter stila (V7, 1.1) |
| Smart Trim, Smart Fix boje | ne | ne | automatska boja | V7, 1.1 |
| Auto Reframe za telefone | ne | ne (ručno) | Smart Reframe (Studio) | V7, 1.1 |
| Zamrznut kadar sa naslovom, video kolaž | zamrzavanje preko brzine; kolaž ručno | ručno | da | V7 pomoćnici |
| Stabilizacija (Shake Stabilizer) | **da** (vid.stab) | **da** | da | već postoji |
| Menjanje vremena, brzina | **da** | **da** | da | već postoji |
| Utišavanje muzike ispod govora (Smart Mix) | **da** (26.9), Audio Mixing Assistant (26.11) | **da** (26.12) | Fairlight | već postoji |
| Govor u titlove | **da** (Whisper, Vulkan od 26.4) | **da** (Whisper) | da | srpski titlovi, latinica i ćirilica |
| Organizer (lica, oznake, albumi) | ne | korpa sa oznakama | media pool | **Album** (gThumb) to radi, jednom za sve programe |
| Gotova podešavanja izvoza za web i telefone | **da**, mnogo | **da** | strana Deliver | prvo AV1 (286 do 291) |
| HDR, 10-bit | **da** (HDR10, HLG od 26.6; HDR pregled još ne radi na Linux-u) | planirano u MLT-u | da | prati autore |
| Prepoznavanje scena, više kamera | ne | **da** | da | Pro mod (Kdenlive) |
| Maske predmeta (AI) | ne | **da** (SAM2, 25.04) | Magic Mask | Pro mod |
| Kompozicija čvorovima, duboka boja, pro zvuk | ne | delimično | Fusion, Color, Fairlight | Pro mod + Natron (848), Ardour (889) |

**Šta to znači:** korisniku nivoa Elements-a Shotcut-u ne fali *snaga motora*, nego *put za početnike* (Brzo, Vođeno, Brzi film, pametni pomoćnici). Baš te delove Neo može da doda **oko** Shotcut-a, preko Neo Vodiča, Albuma i DreamCatcher-a, bez račvanja editora.

## 3. Preobući Shotcut ili Kdenlive, ili nov prozor?

| Opcija | Šta je | Shotcut | Kdenlive | Šta korisnik dobija |
|---|---|---|---|---|
| **A. Samo tema i raspored** | Neo tamna paleta i Qt stilski list, raspored *Jednostavno* (veliki plejer, linija ispod, traka velikih dugmadi), Neo fontovi, jezik, prečice sa Win tasterom | **1,5 do 2,5 č-m**; bez promene koda Shotcut-a | 2,5 do 4 č-m; mnogo više panela, KDE šema boja i XMLGUI menija za skraćivanje | izgled, ali i dalje svi meniji |
| **B. A + nivoi Brzo i Vođeno** | A, plus mala zakrpa za Shotcut za **Prost raspored** (skriva panele, velika dugmad, nudimo je autorima), plus Vođena montaža i Brzi film sa Neo strane (Neo Vodič napiše MLT projekat i otvori ga) | **6 do 8 č-m** (1.0 i 1.1) | 10 do 14 č-m; Kdenlive projekat ima više sopstvene strukture, više za krpljenje i održavanje | osećaj Elements-a, puna snaga Shotcut-a na jedan klik |
| **C. Nov Neo Kit prozor nad MLT-om** | Naš Rust/Neo Kit editor nad MLT motorom | 25 do 45 č-m (bilo koji motor) | isto | pun Neo izgled, ali godine rada da stigne Shotcut; nijedno uputstvo sa mreže više ne važi |

**Zašto je Shotcut lakši:** čisti Qt 6 elementi i QML, malo panela, jedna glavna traka alata, rasporedi se već čuvaju po imenu, projekat je čist MLT XML (pa ga Neo alati mogu sami napisati), i nema KDE Frameworks-a u Linux kutiji. Kdenlive je sagrađen od KDE Frameworks-a (XMLGUI meniji, KXmlGui trake, KDE šeme boja, mnogo panela); svesti ga na osećaj Elements-a znači dirati mnogo više mesta, a svako izdanje Kdenlive-a (tri godišnje) ih pomera.

**Jedno pošteno ograničenje:** Shotcut nema skriptovanje ni D-Bus kao Kdenlive. Neo most (FA-1, `neo-bridge.library`) razgovara sa Shotcut-om tako što **piše MLT XML projekte** i pokreće isti MLT motor (`melt`) za izvoz, a ne daljinskim upravljanjem. To pokriva Vođeno, Brzi film i red izvoza; upravljanje otvorenim Shotcut prozorom uživo traži zakrpu kod autora (*proveriti* sa autorima Shotcut-a).

**Predlog: opcija B na Shotcut-u.** Daje izgled i lakoću koje je vlasnik tražio, sva Shotcut uputstva ostaju tačna, a zakrpe su dovoljno male da ih ponudimo autorima (787, 788).

## 4. Kako to menja mogućnosti i snagu

| | Kdenlive kao NeoFilm u 1.0 (današnji plan) | Shotcut sa Jednostavnim izgledom u 1.0 (ovaj predlog) |
|---|---|---|
| Početnik, dete, škola | strmo; morali bismo mnogo da sakrijemo | **nivoi Brzo i Vođeno**, tamno i mirno |
| Porodični film, svadba, slava, kanal | da | da |
| Mali studio, više kamera, maske, mnogo slojeva efekata | **da** | delimično u 1.0; **u celosti u Pro modu (1.3)** |
| Veličina preuzimanja u Linux kutiji | veća (KDE Frameworks) | manja (samo Qt 6) |
| Izdanja autora za proveru | 3 godišnje, 100 do 150 h godišnje (iz PR-a #287) | Shotcut izlazi skoro svakog meseca, ali je svaka provera manja; oko 80 do 120 h godišnje (*procena*) |
| ARM (Raspberry Pi 5) | Flathub za aarch64 *proveriti* | Flathub aarch64 *proveriti*; tu su proksiji najvažniji |
| Uklapa se u Neo pravila | da | da: i dalje **jedan program, NeoFilm**, funkcije se dodaju njemu, nema nove aplikacije |

## 5. Predlog: NeoFilm sa četiri nivoa

Jedan video program, **NeoFilm**, jedna ikona, jedna stavka u Neo meniju. Unutra je nivo prekidač u meniju Prikaz i u uglu podešavanja (Puma pravilo, 991 do 1000):

| Nivo | EN | Ispod | Verzija | Liči na |
|---|---|---|---|---|
| **Brzo** | Quick | Shotcut, Prost raspored, velika dugmad, vidi se jedna video i jedna muzička linija | 1.0 | Elements *Quick* |
| **Vođeno** | Guided | isti prozor, sa čarobnjakom Neo Vodiča u bočnom panelu (*Iseci dosadan deo*, *Dodaj naslov*, *Muzika ispod govora*, *Napravi za telefon*, *Stari VHS izgled*…) | 1.0 prva 3 vodiča, 1.1 ostali | Elements *Guided* |
| **Stručno** | Expert | pun Shotcut, svi paneli, u Neo tamnoj temi | 1.0 | Shotcut / Elements *Expert* |
| **Pro** | **NeoFilm Pro** | Kdenlive otvara isti projekat (preko OpenTimelineIO-a) za više kamera, maske i dubok niz efekata | 1.3 | Kdenlive u Neo tamnoj temi |

- **Podrazumevano:** Brzo za novog korisnika i u Dečjoj sobi, Stručno kad ga korisnik izabere; izbor se čuva po profilu (`ENVARC:film/level`).
- **Prelazak naviše** je jedan klik (*Prikaz › Nivo › Stručno*); **prelazak u Pro** je *Fajl › Otvori u Pro modu*, koji napiše OTIO fajl i otvori ga u Kdenlive-u; originalni Shotcut projekat ostaje.
- **Meniji i tasteri:** ikona NeoFilm u Start › Video i padajući meni *NeoFilm › Nivo*; prečice sa Win tasterom, nijedna na Z ili Y; Neo DOS `FILM LEVEL QUICK | GUIDED | EXPERT | PRO`, `FILM NEW FROM ALBUM`, `FILM ENGINE`.
- **Jednostavan izgled (Simple) uključen ili isključen (vlasnik, 23. decembar 2026):** *Podešavanja › Video › Jednostavan izgled* (i NeoFilm › Podešavanja) je jedan prekidač, podrazumevano **Uključeno**. **Uključeno**: tamna tema *Montažna sala* i Jednostavan raspored (traka velikih dugmadi, veliki plejer). **Isključeno**: običan Shotcut izgled i raspored, prati izgled stola (svetao ili taman). Nivo (Brzo, Vođeno, Stručno, Pro) i prekidač su nezavisni, pa i Stručno može u Jednostavnom izgledu. Čuva se po profilu u `ENVARC:film/simple` (`ON` / `OFF`); Neo DOS `FILM LOOK SIMPLE ON | OFF`; padajući meni *NeoFilm › Prikaz › Jednostavan izgled*. Deo V1 i V2.
- **Tamna tema:** *Montažna sala* (EN *Editing Room*): Neo tamna paleta nad Fusion Dark, mekši kontrast, Neo boja naglaska; svetla varijanta prati izgled stola. Inspirisano tamnim montažnim salama televizija i sivom Elements-a (Adobe, 2023).

**Ime jednostavnog editora:** radno ime je bilo „Video Elements", ali *Elements* je deo Adobe-ovih imena proizvoda (Premiere Elements, Photoshop Elements). Vlasnik je odlučio (23. decembar 2026): zove se **Simple / Jednostavno** (*NeoFilm Jednostavno*, EN *NeoFilm Simple*), a prekidač je *Jednostavan izgled*. Premiere Elements ostaje samo uzor sa kojim poredimo (D2).

## 6. Može li se video motor menjati kao web motor ili audio sloj?

| Sloj | Šta je | Može li da se menja? | Kao |
|---|---|---|---|
| **Motor montaže** | MLT (vremenska linija, filteri, prelazi, format projekta) | **Ne treba**: i Shotcut i Kdenlive koriste MLT. Drugi motori (GStreamer Editing Services ispod Pitivi-ja, Olive-ov motor) imaju druge formate projekta, pa bi promena bila samo *izvoz* | ne kao web motor: svi web motori čitaju isti HTML; editori nemaju jedan zajednički format projekta |
| **Razmena projekta** | OpenTimelineIO (OTIO): Kdenlive ga uvozi i izvozi od 25.04; za Shotcut preko MLT adaptera (*proveriti*) | **Da**, izvozom i uvozom | kao *Konvertuj u…* |
| **Dekodiranje i kodiranje** | FFmpeg softverski; VA-API i oneVPL (Intel Arc), VA-API (AMD), NVENC/NVDEC (NVIDIA), V4L2 (Pi 5); kasnije Vulkan Video | **Da**, bira sam ili ručno | **kao audio sloj** (Sonic Weapon: ALSA → PipeWire, najbolji režim sam) |
| **Obrada** | CPU 8-bit, CPU ili GPU 10-bit (Shotcut režimi obrade) | **Da**, podešavanje | kao profili efekata po GPU klasi ([EYE-CANDY.sr.md](EYE-CANDY.sr.md)) |
| **Prikaz** | OpenGL, Vulkan (Shotcut na Linux-u od 26.6) | **Da**, podešavanje | kao Neo RTG profili |

Dakle Neo može da ponudi **Podešavanja › Video › Motor** sa *Automatski* (podrazumevano) i izborom po sloju, prikazano u jednom redu tokom izvoza (*Izvozim na Intel Arc, AV1, GPU 10-bit*), i `FILM ENGINE` u Neo DOS-u. Motor montaže ostaje MLT za sve nivoe, i baš to omogućava „jedan video program od Brzo do Pro".

## 7. Srpski i jugoslovenski ugao

| Ideja | Šta |
|---|---|
| Paket naslova | *Slava*, *Svadba*, *Matura*, *Školska priredba*, *Vesti* u stilu večernjeg dnevnika iz 80-ih; latinica i ćirilica, ispravna srpska slova (Š Đ Č Ć Ž i ćirilični oblici) |
| Vođena montaža *Stari VHS* | izgled kućne kasete iz 80-ih (*Yugo VHS*): šum, razlivena boja, datum u uglu |
| Titlovi | govor u tekst na srpskom (Whisper, `sr`), latinica ili ćirilica jednim prekidačem, isto kao u Bioskopu |
| Arhiva | FFV1 original (već u 286 do 291), format koji koriste filmske arhive; podešavanje *Za arhivu* u duhu Jugoslovenske kinoteke |
| Inspirisano | Avala film i Neoplanta (jugoslovenski filmski studiji); montažne sale TV Beograd (RTB) |
| Doprinos autorima | srpski prevod Shotcut-a održavan na 100 % (deo koraka 788) |

## 8. Kdenlive u 1.3 i Shotcut sa Jednostavnim izgledom u 1.0: za i protiv

| | Za | Protiv |
|---|---|---|
| **Obim i rizik 1.0** | Jedan prostiji program za podešavanje u 1.0 (Kdenlive deo koraka 727 izlazi); manje preuzimanje u Linux kutiji | Shotcut treba naučiti i podesiti umesto toga; posao na 727 se menja, ne nestaje |
| **Šta vlasnik želi** | Taman, jednostavan editor kao Elements već u prvom izdanju | — |
| **Snaga za profesionalce** | Pro mod u 1.3 je i dalje Kdenlive, sa svom snagom | Studio korisnici čekaju više kamera i maske do 1.3 (do tada mogu sami da instaliraju Kdenlive sa Flathub-a) |
| **Motor i formati** | Isti MLT motor, isti FFmpeg, kodeci i hardversko kodiranje, pa 286 do 291 ostaju važeći | OTIO most između dva editora je nov posao (V8) i u prenosu gubi neke efekte (*proveriti*) |
| **Doprinos autorima** | Male, jasne zakrpe (Prost raspored) lakše se prihvataju | Dugoročno dva projekta za praćenje (Shotcut od 1.0, Kdenlive od 1.3) |
| **Zašto 1.3, a ne 1.2** | 1.2 je blizu granice od 250 č-m ([ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md)); Pro mod sa mostom je više od 5 č-m | Ako 1.2 kasnije ima mesta, Pro mod može da se pomeri napred |
| **Uputstva i navike** | I Shotcut i Kdenlive uputstva ostaju tačna | Ko dolazi sa Premiere Pro-a, Kdenlive mu je bliži; to čeka 1.3 |

**Predlog: da.** Shotcut sa Jednostavnim izgledom kao NeoFilm u 1.0, Kdenlive kao Pro mod NeoFilm-a u 1.3.

## 9. Koraci (rezervisani 23. decembra 2026)

Main se danas završava na koraku **1000**; otvoreni PR-ovi #284, #286 i #287 drže 1001 do 1091. Vlasnik je usvojio ovu stranu i rezervisao **1092 do 1101** 23. decembra 2026.

| Korak (privremeno) | Šta | Verzija | Rad | Inspirisano |
|---|---|---|---|---|
| V1 / 1092 | **NeoFilm na Shotcut-u**: Flatpak u Linux kutiji, tamna tema *Montažna sala* (Fusion Dark + Neo paleta i stilski list), Neo fontovi i jezik, prečice sa Win tasterom; zamenjuje Kdenlive deo koraka 727 | 1.0 | 1,5 č-m | Premiere Elements (Adobe, Windows i macOS, 2004; 2023 kao uzor); Shotcut (Meltytech, 2011) |
| V2 / 1093 | **Nivo Brzo**: Prost raspored (traka velikih dugmadi, vidi se jedna video i jedna muzička linija, veliki plejer); zakrpa ponuđena autorima | 1.0 | 2 č-m | Elements Quick view (Adobe, 2010-te) |
| V3 / 1094 | **Nivo Vođeno** kroz Neo Vodič (neo-guide.library): prva 3 vodiča u 1.0, još 10 u 1.1 | 1.0 / 1.1 | 1 + 1,5 č-m | Elements Guided Edits (Adobe, 2010-te) |
| V4 / 1095 | **Brzi film** iz izbora u Albumu ili DreamCatcher table (piše MLT projekat, muzika iz Gramofona); spaja se sa FA-5 / 1084 | 1.1 | 1,5 č-m | Elements Instant Movie (Adobe, 2000-te) |
| V5 / 1096 | **Srpski paket naslova i prezentacija**, latinica i ćirilica, izgled *Yugo VHS* | 1.0 | 1 č-m | Elements Motion Titles (2020-te); naslovi Dnevnika TV Beograd (80-te) |
| V6 / 1097 | **Podešavanja › Video › Motor** po sloju, `FILM ENGINE`, izveštaj o motoru u jednom redu pri izvozu | 1.0 | 1 č-m | Sonic Weapon (Neo, 331); izbor kodera u HandBrake-u (2003) |
| V7 / 1098 | **Pametni pomoćnici**, lokalni i offline, isključeni dok se ne uključe: Smart Trim, Smart Fix boje, Auto Reframe za telefone, zamrznut kadar sa naslovom, kolaž, filter stila | 1.1 | 4 č-m | Elements 2023 Artistic Effects, Smart Trim, Auto Reframe (Adobe) |
| V8 / 1099 | **Otvori u Pro modu**: OTIO most Shotcut → Kdenlive i nazad gde može | 1.3 | 2 č-m | OpenTimelineIO (Pixar, 2017) |
| V9 / 1100 | **Pro mod NeoFilm-a = Kdenlive**: Kdenlive delovi koraka 727 i 847, 848 prelaze ovde, Neo tamna tema za Kdenlive | 1.3 | 3 č-m (plus premešteni Kdenlive posao) | Kdenlive (KDE, 2002) |
| V10 / 1101 | Provera u 1.3, uz 1091: zadržati Shotcut + Kdenlive, ili jedan sopstveni Neo Kit prozor nad MLT-om (opcija C) | 1.3 | 0,25 č-m | — |

**Ukupno:** 1.0 oko **6,5 č-m** (V1, V2, prvi deo V3, V5, V6), 1.1 oko **7 č-m** (ostatak V3, V4, V7), 1.3 oko **5,25 č-m** (V8 do V10). Kdenlive deo koraka 727 (oko 0,3 č-m) izlazi iz 1.0 u 1.3.

## 10. Odluke (sve doneo vlasnik 23. decembra 2026)

| # | Pitanje | Predlog |
|---|---|---|
| D1 | Ime pro moda (VideoCraft je danas konvertor) | **Odlučio vlasnik (23. decembar 2026): NeoFilm Pro**; VideoCraft ostaje konvertor |
| D2 | Javno ime jednostavnog editora | **Odlučio vlasnik (23. decembar 2026): Simple / Jednostavno** (*NeoFilm Jednostavno*, EN *NeoFilm Simple*), ne *Elements* |
| D3 | Kdenlive u 1.3 i Shotcut sa Jednostavnim izgledom u 1.0 | **Odlučio vlasnik (23. decembar 2026): da**, NeoFilm Pro (Kdenlive) u 1.3 |
| D4 | Opcija B (male zakrpe za Shotcut, ponuđene autorima) ili samo A (bez zakrpa) | **Odlučio vlasnik (23. decembar 2026): B**, sve zakrpe za Shotcut prihvaćene |
| D5 | Podrazumevani nivo za novog korisnika | **Odlučio vlasnik (23. decembar 2026): Brzo**; Dečja soba uvek Brzo ili Vođeno |
| D6 | Jednostavan izgled kao prekidač | **Odlučio vlasnik (23. decembar 2026)**: jedan video program sa nivoima, a tamni Jednostavan editor uključen ili isključen u Podešavanjima |

## Izvori

[Premiere Elements 2023, šta je novo (Adobe)](https://helpx.adobe.com/premiere-elements/desktop/using/whats-new-2023.html) · [Shotcut blog (izdanja 26.1 do 26.11)](https://shotcut.org/blog/) · [Shotcut 26.6: HDR](https://shotcut.org/blog/new-release-26.6.25/) · [Shotcut 26.9 (Phoronix)](https://www.phoronix.com/news/Shotcut-26.9) · [Stanje Kdenlive-a 2026](https://planet.kde.org/kdenlive-2026-04-18-state-of-kdenlive-2026/) · [Kdenlive 26.04](https://kdenlive.org/news/releases/26.04.0/) · [Kdenlive 26.12 (Linuxiac)](https://linuxiac.com/kdenlive-26-12-video-editor-adds-automatic-audio-ducking-11-new-effects/) · [DaVinci Resolve (Blackmagic Design)](https://www.blackmagicdesign.com/products/davinciresolve/) · [DaVinci Resolve 20 vodič kroz nove funkcije](https://documents.blackmagicdesign.com/SupportNotes/DaVinci_Resolve_20_New_Features_Guide.pdf)

## 11. Ista ideja za ceo OS (23. decembar 2026)

Vlasnik, iste večeri: *„Ugradi Jednostavno (simple, tamna tema), tj. jednostavno-lako mod prikaza, kao princip za sve Neo aplikacije, čak i igre. Takođe i princip da što više koriste mogućnosti OS-a.”* Oba su sada pravila na vrhu [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md):

| Pravilo | Šta | Korak |
|---|---|---|
| Jednostavan izgled svuda | svaki Neo program i igra ima taman Jednostavan izgled sa glavnim radnjama napred; jedan prekidač za sistem i po jedan za program; `SIMPLE`, `ENVARC:simple`; u igrama veliki meniji, podrazumevani tasteri, lak nivo | **1118** (`neo-ui.library`, prvo programi stola i Arkada), 1.0, 2 č-m |
| Pun OS | datatipovi, logička imena, Lux port, Plumber, Vremeplov, Mozak, DreamCatcher, Gramofon, Pločice, Pomoć, Neo DOS i Neo BASIC umesto sopstvenih kopija svakog programa; proverava se pre nego što se korak računa kao završen | bez koraka, svaki korak nosi svoj deo |

Koraci 1102 do 1117 su zauzeti drugim otvorenim predlozima (Enforcer 1102 do 1113, uvoz u pregledač 1114 do 1117), pa je ovaj korak **1118**; sledeći slobodan: **1119**.
