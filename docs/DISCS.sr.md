# DVD i Blu-ray: snimanje kroz fajl sistem, slike u oba smera, puštanje (koraci 869 i 870)

Vlasnik je tražio (17. decembar 2026) punu podršku za DVD i Blu-ray: **transparentno snimanje kroz fajl sistem na RW medijima**, snimanje **iz i u ISO, IMG i slične fajlove** i **puštanje koliko god slobodan softver dozvoljava**. Ova strana je predlog rešenja i otvorena rasprava. Samo dokumentacija, ništa nije kodirano. Koraci 869 (snimanje i slike, 1.1, 2 č-m) i 870 (puštanje, 1.1, 1,5 č-m) su u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Prvo x86_64, ARM stub. Bilo koji USB ili SATA optički uređaj; ništa ne traži Neo hardver.

## 0. Šta je plan već imao (provereno u main-u 17. decembra 2026)

| Korak | Šta pokriva | Šta ne pokriva |
| --- | --- | --- |
| 343 | ISO 9660 i UDF handleri u Tvrđavi, **samo čitanje** | snimanje |
| 215 | Montiranje ISO-a desnim klikom, samo čitanje, *Montiraj* i *Izbaci* u Ormaru | IMG, BIN i CUE, disk u sliku |
| 362 | Vremeplov snima **rezervnu kopiju** na CD, DVD ili Blu-ray i deli je na više diskova | drugo snimanje, fajl sistem na RW |
| 310 do 315 | Disk režim Gramofona: **audio CD** | video DVD i Blu-ray |

Dakle snimanje kroz fajl sistem na RW medijima, slike u oba smera i puštanje videa nisu imali korak. Koraci 869 i 870 ih dodaju i koriste handlere iz 343 i 215 i kod za snimanje iz 362, pa se ništa ne radi dvaput.

## 1. Rešenje u jednoj tabeli

| Deo | Šta vidiš | Kako radi | Slobodan softver ispod (licence proveriti) |
| --- | --- | --- | --- |
| **Fajl sistem na RW medijima** | Ubaciš DVD+RW, DVD-RW, DVD-RAM ili BD-RE i on se u Ormaru pojavi kao disk: kopiraš, preimenuješ, brišeš, kao na stiku | Neo handler `UDF:` u `DEVS:` (pravilo modularnosti) piše UDF 2.01 direktno na uređaj MMC komandama; DVD+RW, DVD-RAM i BD-RE se pišu nasumično u blokovima od 32 KiB (DVD) ili 64 KiB (BD), DVD-RW se prvo prebaci u restricted overwrite; upisi se keširaju u RAM-u i spuštaju na *Izbaci* ili posle kratke tišine, uz lampicu *Snimam… ne vadi disk* | naš handler; znanje o UDF-u iz udftools (GPL) i Linux UDF drajvera |
| **Mediji za jedno snimanje** (DVD±R, BD-R) | *Fascikla za snimanje* na stolu: prevučeš fajlove, pritisneš *Snimi*; kasnije *Dodaj na disk* dopisuje novu sesiju | Priprema u `TEMP:`, pa se snima cela sesija; više sesija za kasnije dodavanje | libburnia: libburn i libisofs, xorriso (GPL; naš ISO build već koristi xorriso) |
| **Slika na disk** | Desni klik na ISO ili IMG › *Snimi na disk*; Neo DOS `DISC BURN <slika>` | Sirovo snimanje slike, pa čitanje nazad i provera SHA-256 | libburn ili growisofs (dvd+rw-tools, GPL) |
| **Disk u sliku** | Desni klik na disk › *Sačuvaj disk kao sliku*; `DISC IMAGE <fajl> [FORMAT=ISO|BIN]` | Diskovi sa podacima u ISO; audio i mešoviti CD-ovi u BIN i CUE; loši sektori se ponavljaju kao u ddrescue i navode u izveštaju | libburn, cdrdao (GPL), naša logika ponavljanja |
| **Fascikla u sliku** | Desni klik na fasciklu › *Napravi sliku diska*; `DISC MAKE <fascikla> <fajl>` | ISO 9660 sa Joliet i Rock Ridge, plus UDF za fajlove veće od 4 GiB, ćirilična imena ostaju | libisofs, xorriso |
| **Otvori sliku bez diska** | Dupli klik na ISO, IMG, BIN i CUE, NRG, MDF i MDS ili CHD i ona se montira samo za čitanje u Ormaru | Loop montiranje kroz iste handlere kao pravi disk | naši handleri; libcdio (GPL) za retke formate; chdman (MAME, BSD) za CHD |
| **Brisanje i formatiranje** | *Obriši disk* (brzo ili potpuno), *Formatiraj za fajlove* (UDF) | MMC komande blank i format | libburn |
| **Puštanje DVD-a** | Bioskop se otvori na disku: meniji, poglavlja, audio trake, titlovi; izgled kao Disk režim Gramofona | libdvdnav i libdvdread nad FFmpeg-om; hardversko dekodiranje kroz VA-API gde ga karta ima (vlasnikova Arc B580 dekodira MPEG-2 i H.264) | libdvdnav, libdvdread (GPL), FFmpeg (LGPL i GPL) |
| **Puštanje Blu-ray-a** | Isto, sa BD menijima | libbluray; BD-J (Java) meniji samo ako je instaliran Java runtime, inače *prost meni* (lista naslova) | libbluray (LGPL), opciono OpenJDK |

## 2. Puštanje: šta slobodan softver može, a šta ne

| Disk | Radi u Neo-u? | Zašto |
| --- | --- | --- |
| Tvoj video DVD, DVD sa kamere, domaći Blu-ray ili AVCHD | **Da, potpuno** | Nema šifrovanja |
| Komercijalni DVD sa CSS-om | **Ne odmah** (vidi pitanje A) | Treba CSS dešifrovanje (libdvdcss); zakon o probijanju zaštite se razlikuje po zemljama |
| Komercijalni Blu-ray (AACS, BD+) | **Ne** | Trebaju AACS ključevi i BD+ kod koje Neo neće isporučiti (libaacs, libbdplus bez ključeva) |
| 4K Ultra HD Blu-ray (AACS 2.0) | **Ne** | Ne postoji slobodan put |
| Audio CD, Video CD, Super Video CD | **Da** | Disk režim Gramofona i Bioskop |
| Regionalni kodovi | Nikad ne menjamo region uređaja | RPC-2 je u firmveru uređaja; promena je ograničena i može da zaključa uređaj |

Kad disk ne može da se pusti, Bioskop to iskreno kaže jednom rečenicom (*„Ovaj disk je zaštićen od kopiranja; Neo ne može da ga pusti”*) i ne zamrzne se.

## 3. Rasprava (otvorena pitanja)

| | Pitanje | Opcije | Predlog |
| --- | --- | --- | --- |
| **A** | CSS na komercijalnim DVD-ovima | 1) Neo ne isporučuje libdvdcss, iskrena poruka; 2) Neo ga isporučuje; 3) poseban opcioni paket koji korisnik doda | **1** dok se ne proveri srpski i EU zakon (Zakon o autorskom i srodnim pravima, EU Direktiva 2001/29/EZ); izbor je vlasnikov posle te provere |
| **B** | BD-J meniji traže Javu (oko 40 do 50 MB) | 1) nikad; 2) opcioni paket; 3) uvek | **2**: podrazumevano prost meni naslova |
| **C** | CD-RW u handleru `UDF:` | CD-RW traži fiksne pakete i spor je | **Kasnije**: slike i Fascikla za snimanje na CD-RW sada, UDF samo ako neko traži |
| **D** | Kada se RAM keš spušta na disk | samo na Izbaci, ili i posle 5 s tišine | **Oba**, uz lampicu; nestanak struje može da izgubi najviše poslednjih 5 s |
| **E** | Vlasnikov uređaj | WRX80 test PC možda nema optički uređaj | **Pitati vlasnika**; USB DVD ili BD rezač je dovoljan za test |
| **F** | Linux drajver za packet writing (pktcdvd) | zastareo je u novijim Linux kernelima (proveriti) | Naš handler, ne pktcdvd; Linux kutija samo kao rezerva |

## 4. Inspirisano

| Izvor | Platforma | Godina |
| --- | --- | --- |
| DirectCD (Adaptec), packet writing | Windows | 1990-e |
| Toast (Astarte, kasnije Roxio) | Mac | 1990-e |
| Fascikle za snimanje (Burn folders) | Mac OS X | 2000-e (proveriti) |
| growisofs i dvd+rw-tools (Andy Polyakov) | Linux | 2000-e |
| K3b | Linux (KDE) | od 1998 |
| libburnia (libburn, libisofs, xorriso) | Linux i BSD | od 2006 |
| VLC (VideoLAN) | više platformi | 2001 |
| CDTV i CD32 plejeri (Commodore) | Amiga | 1991, 1993 |

## 5. Meniji i komande

- Start meni › Diskovi (na mestu Ormara u meniju, nema novog programa); pull-down Ormar › Disk › *Snimi*, *Sačuvaj kao sliku*, *Obriši*, *Formatiraj za fajlove*, *Izbaci*.
- Bioskop › Fajl › *Otvori disk*; Gramofon › Režim › Disk za audio CD-ove.
- Neo DOS: `DISC INFO`, `DISC BURN`, `DISC IMAGE`, `DISC MAKE`, `DISC ERASE`, `DISC FORMAT`, `DISC EJECT`.

**Srpski aspekt:** imena diskova i fajlova na ćirilici ostaju (Joliet i UDF su Unicode); *Sačuvaj disk kao sliku* je najbrži način da se spasu porodični DVD-ovi i školski CD-ovi iz 2000-ih pre nego što izblede; vodič *Spasi stare diskove* u Neo Vodiču (852).
