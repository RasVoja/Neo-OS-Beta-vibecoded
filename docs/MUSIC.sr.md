# Muzika i svakodnevni programi: HippoPlayer, qBittorrent, Hydrogen, trekeri, Neo CD plejer, Sonic Weapon

[English](MUSIC.md) · **Srpski** · Plan, 27. novembar 2026, dopunjeno 29. novembra 2026.

Odluke vlasnika projekta, uz ono što svaka traži da bi mogla da počne. Licence su kako su nađene 27. novembra 2026. i pre ubacivanja bilo kog koda moraju ponovo da se pročitaju u fajlovima samog projekta. NBPOS je GPLv3 ili novija; program pod drugom licencom ide kao **poseban program** (pravilo je u [AMIGA.sr.md](AMIGA.sr.md)).

**Obim: svih osam stavki je [1.0].** Nijedna ne traži Neo hardver; rade na običnim x86_64 i ARM računarima, prvo preko Flatpaka u Linux boxu, kasnije izvorno gde se isplati. qBittorrent je i način na koji Gramofon i treker preuzimaju velike slobodne muzičke zbirke, kao što su albumi pod Creative Commons licencom i arhive modula, a Brava ga ograničava na folder za preuzimanje.

| # | Stavka | Licenca (proveriti ponovo) | Plan | Prvo treba |
| --- | --- | --- | --- | --- |
| M1 | **HippoPlayer** kao audio engine za Gramofon | MIT i Apache prema Arch paketu; dodaci poput UADE imaju svoje licence | Uzima se jezgro plejera i njegovi dodaci za Amiga, C64 i čip formate. Neo-ov Gramofon zamenjuje njegov Qt prozor. Uklapa se u „Paula režim” za MOD muziku iz specifikacije | Zvučni drajver i softverski mikser; Linux box dok jezgro ne bude građeno nativno |
| M2 | **qBittorrent** kao torrent aplikacija | GPL, verziju proveriti | Qt program, pa radi u Linux boxu. Brava mu daje mrežu i jedan folder za preuzimanje (Sanduče), ništa drugo | Mrežni stek, Linux box, Brava |
| M3 | **Hydrogen** bubnjarska mašina | GPL-2.0 ili novija | Poseban program u Linux boxu, zvuk preko Neo zvučnog servera | Zvučni server, Linux box |
| M4 | **Beatmaker sa jezičkim modelom** | biće izabrano | Lokalni model (bez oblaka) piše bubnjarske obrasce iz tekstualnog opisa i predaje ih Hydrogenu kao fajl pesme ili MIDI. Uvek prvo pregled, uvek može da se poništi. Na običnom računaru radi na procesoru sa malim modelom | M3, okruženje za lokalne modele (treba i za Pitaj Neo) |
| M5 | **Treker** (OpenMPT sa mogućnostima Schism Trackera i MilkyTrackera) | OpenMPT BSD-3-Clause; Schism i MilkyTracker GPL (proveriti) | **Odlučeno 27. novembra 2026: Neo treker**, građen na libopenmpt, koji dodaje Schism-ov i MilkyTracker-ov rad sa tastature i mogućnosti. OpenMPT radi samo na Windowsu; pokretanje u Windows boxu ostaje opciona rezerva | Zvučni server, MIDI portovi |
| M6 | **Uzajamna razmena** trekera, Hydrogena i beatmakera | n/a | Živi MIDI između programa preko imenovanih Exec-N portova (`midi.*`, plus USB MIDI uređaji). Stemovi kao WAV fajlovi: svaki program izvozi u jedan zajednički folder Stemovi, ostali odmah vide novi fajl (okidač u Ormaru) i mogu da ga uvezu | M3 i M5, portovi za poruke (gotovo) |
| M7 | **Disk režim, Neo CD plejer** (režim Gramofona, ne nov program) | libcdio GPL-3.0 ili novija, GStreamer LGPL (proveriti) | Audio CD, fajlovi, internet radio i podkasti sa izgledom plejera na 3DO-u i CDTV/CD32: disk koji se vrti, omot koji se sam nađe, Koncertni režim, snimanje u biblioteku; vidi ispod | Zvučni server, USB mass storage, Neo Kit |
| M8 | **Sonic Weapon, zvučni sistem**, i **muzički vidžet** sa medijskim tasterima ([WIDGETS.sr.md](WIDGETS.sr.md)) | ALSA LGPL/GPL, PipeWire MIT (proveriti) | Jedan put zvuka od Sound Blastera 16 do profesionalnih kartica: HDA/AC'97/USB → ALSA → PipeWire, najbolji režim se nađe sam; Gramofon umanjen je vidžet; medijski tasteri i glasovne komande; vidi ispod | Linux domen drajvera, USB, Neo Kit |

**Od 28. novembra 2026** bitmejker (M4) i treker (M5) nisu zasebni programi: nalaze se u režimu **Produkcija** u Gramofonu, po pravilu *prvo proširi program, pa dodaj novi* ([MORE-IN-EACH.sr.md](MORE-IN-EACH.sr.md), E4).

## M7: Disk režim, Neo CD plejer (dodato 29. novembra 2026)

**Odluka vlasnika projekta, 29. novembar 2026:** CD plejer koji izgleda kao plejeri na 3DO-u i na Amigi CDTV i CD32, a ume sve ono što te mašine nikad nisu umele. Po pravilu *prvo proširi program, pa dodaj novi* to **nije nov program**: to je režim **Disk** u Gramofonu, pored Biblioteke i Produkcije. Ubaciš CD i Gramofon se otvori na njemu. **[1.0]**: treba mu običan USB ili SATA optički uređaj, ili nikakav (slike diska i fajlovi sviraju isto); ništa ne traži Neo hardver.

**Zašto.** Plejeri na 3DO-u, CDTV-u i CD32 su bili lepi za gledanje, preko celog ekrana i za fotelju, ali su umeli samo da sviraju disk iz uređaja. CD plejeri na Amiga desktop sistemima su otišli na drugu stranu: mali pomoćni prozor sa play, stop i brojem pesme, bez omota, često i bez imena pesama. Disk režim čuva izgled i dodaje sve što muzički plejer danas ume.

### Izgled

- **Disk koji se vrti** u sredini: na njemu je odštampan omot, ubrza na play, uspori i stane na pauzi, odsjaj svetla se okreće sa njim; može da se povuče rukom da se premota pesma. Smanjeno kretanje (pristupačnost) pokazuje disk koji miruje.
- **Omot i imena pesama nalaze se sami:** preko MusicBrainz Disc ID-a diska (TOC) i Cover Art Archive-a za sliku; GnuDB kao rezerva (sam freedb je ugašen 2020); prvo CD-Text sa diska kad ga ima. Nađeno jednom, čuva se offline u biblioteci; bez mreže disk i dalje svira sa *Pesma 1, 2, 3*.
- **Koncertni režim:** ceo ekran, za televizor i fotelju: veliki omot, naslov, vreme, iza toga projectM vizualizacija ili svetlosna predstava u stilu starih konzola; upravljanje tastaturom, daljinskim (Linux CEC i IR tasteri) ili džojpedom (A play/pauza, ramena prethodna/sledeća pesma, kao na CD32 padu), sa istim podešavanjem kontrolera kao u Arkadi. Čuvar ekrana se nikad ne pali dok svira Koncertni režim.
- **Tekst pesme preko slike, po izboru i isključen po podrazumevanom:** sinhronizovani stihovi red po red iz lokalnog `.lrc` fajla pored albuma ili sa otvorenog servisa LRCLIB; samo se prikazuju, nikad ne idu uz NBPOS.
- Četiri skina za početak: *Platinum* (podrazumevani, sa Dijanom koja tapka nogom na Traci), *CDTV* (crno i srebrno), *CD32* (plava i dugmad sa pada), *3DO* (duboki svemir i svetlosni tragovi); originalni crteži u duhu tih plejera, ne kopije.

### Šta svira

- **Audio CD** (CD-DA) sa CD-Textom, **CD+G** karaoke grafiku, **Video CD** predaje Bioskopu; mešoviti CD-ovi (igra sa muzičkim numerama) pokazuju muzičke numere, a deo sa podacima nude Arkadi.
- **Fajlove:** FLAC, MP3, Ogg Vorbis, Opus, AAC, WAV, AIFF, ALAC, i muziku u modulima preko HippoPlayer-a (M1); slike diska (`.cue`/`.bin`, `.iso`, `.chd`) montirane desnim klikom, kao u [MORPHOS.sr.md](MORPHOS.sr.md), sviraju kao pravi disk.
- **Sviranje bez pauza** (gapless, bez rupe između pesama na živom albumu) i **ReplayGain** (sve pesme jednako glasne), preko GStreamer-a.
- **Internet radio:** stanice iz otvorenog imenika radio-browser.info, čuvaju se kao omiljene, snimaju u fajl samo gde stanica to dozvoljava.
- **Podkasti:** pretplata adresom feeda, epizode se preuzimaju u offline red zajednički sa vidžetom Vesti, plejer pamti gde si stao. Bez naloga, bez preporuka, bez push poruka.

### Fizički CD

- **Samo se montira:** disk se pojavi na stolu kao ikona sa imenom albuma (*Audio CD: ime albuma*) i u Ormaru; Neo DOS ga vidi kao `CD0:`, sa pesmama kao fajlovima (`CD0:Track01.wav`).
- **Izbaci** na ekranu, tasterom za izbacivanje na tastaturi, prevlačenjem ikone u Kantu (kao na klasičnom Macu, gde to nikad ništa ne briše) i `EJECT` u Neo DOS-u.
- **Snimi u biblioteku:** jedno dugme, sigurno čitanje sa libcdio-paranoia, provera preko AccurateRip-a, FLAC (ili Opus za telefon) sa oznakama i omotom sa MusicBrainz-a; rezultat se kaže običnim rečima (*13 pesama, sve tačne*).

### Inspirisano

- Inspirisano: 3DO CD Player (The 3DO Company, 1993; detalj proveriti), Amiga CDTV Player (Commodore, 1991), audio CD plejer na Amigi CD32 (Commodore, 1993).
- Inspirisano: Virtual Light Machine na Atari Jaguar CD-u (Jeff Minter, 1995) za svetlosnu predstavu u Koncertnom režimu; Exact Audio Copy (Windows, 1998) i AccurateRip (2002) za sigurno snimanje; CD-Text (Sony i Philips, 1996); izbacivanje prevlačenjem u Kantu (klasični Mac OS, 1984).

### Biblioteke i licence (proveriti ponovo)

libcdio i libcdio-paranoia (GPL-3.0 ili novija i GPL), GStreamer (LGPL-2.1), projectM (LGPL-2.1), MusicBrainz podaci (osnovni podaci CC0) i Cover Art Archive (svaka slika pod svojim uslovima), GnuDB, LRCLIB (stihovi se prikazuju, nikad se ne čuvaju u sistemu), radio-browser.info.

### Koraci kodiranja 310 do 315 (oko 6 čovek-meseci)

| Korak | Šta |
| --- | --- |
| 310 | Audio CD: drajver optičkog uređaja (ATAPI preko SATA i USB mass storage), samo montiranje, ikona diska, `CD0:`, Izbaci (ekran, taster, Kanta, `EJECT`) |
| 311 | Disc ID, CD-Text, traženje na MusicBrainz-u, Cover Art Archive-u i GnuDB-u, čuva se offline |
| 312 | Izgled Disk režima: disk koji se vrti, spisak pesama, četiri skina, tasteri džojpeda i daljinskog |
| 313 | Koncertni režim: ceo ekran, projectM i svetlosna predstava, tekst pesme (po izboru) |
| 314 | Gapless i ReplayGain, svi formati fajlova, slike diska, CD+G, Video CD u Bioskop |
| 315 | Snimi u biblioteku (paranoia, AccurateRip, FLAC/Opus, oznake), internet radio, podkasti |

Prvo treba: zvučni drajver i zvučni server (korak 1 redosleda ispod), USB mass-storage drajver, Neo Kit; mreža za traženje podataka (svira i bez nje).

**Demo i video (planirano):** HTML demo stranica *Neo CD plejer* (SR `neo-cd-plejer.html`, EN `neo-cd-player.html`) sa diskom koji se vrti, Koncertnim režimom i četiri skina, i kratak video, prave se na sledećoj prekretnici za renderovanje, ne sada.

## M8: Sonic Weapon, zvučni sistem (dodato 29. novembra 2026)

**Odluka vlasnika projekta, 29. novembar 2026.** Moto: **„Low end sound chip required, best sound given always.”** (Dovoljan je i najslabiji zvučni čip, a zvuk je uvek najbolji mogući.) Radi svaki zvučni čip, od Sound Blastera 16 do moderne profesionalne zvučne kartice, i NBPOS uvek daje najbolji zvuk koji taj čip ume, a da korisnik ne bira drajvere, frekvencije ni bafere. **[1.0]**: radi na običnim računarima i na Raspberry Pi 5; bez Neo hardvera.

**Kako je napravljen (lanac):** zvučni čip → drajver (Intel HDA, AC'97, USB Audio Class 1, 2 i 3, Sound Blaster 16 i kompatibilni, HDMI i DisplayPort zvuk sa grafičke kartice, Bluetooth A2DP i LE Audio, profesionalne kartice) → ALSA sloj u Linux domenu drajvera → **PipeWire** kao jedan zvučni server i za Neo programe i za programe iz Linux kutije (PulseAudio i JACK programi rade preko njega) → svaki program. Neo programi vide jedan mali zvučni API iznad toga, na način na koji je Amigin AHI svakom programu dao jedan put do svake zvučne kartice.

- **Sam nađe karticu i izabere najbolji režim:** najveću dubinu bita i frekvenciju koju čip stvarno radi (bez nepotrebnog preračunavanja: CD od 44,1 kHz ostaje 44,1 kHz na kartici koja to može), pravi raspored kanala (stereo, 5.1, 7.1) i izlaz koji je uključen (prepoznavanje utikača na HDA: slušalice unutra, zvučnici isključeni).
- **Dva profila, biraju se sami:** *Svakodnevni* (veći bafer, štedi struju, bez krčanja na sporom računaru) i *Studio* (mali bafer, malo kašnjenje, za Produkciju u Gramofonu, Hydrogen, treker i Decks); Studio se sam uključi kad muzički program otvori ulaz ili MIDI port, i vrati se posle.
- **Profesionalne kartice:** višekanalni USB i PCIe zvučni interfejsi (oni kojima na Windowsu treba ASIO) rade kao uređaji po standardu klase preko ALSA i PipeWire profila za profesionalni zvuk, svi ulazi i izlazi po imenu, sa malim kašnjenjem; kartica kojoj treba poseban firmver ili sopstveni mikser to jasno kaže u Podešavanja › Zvuk.
- **I stari i mali čipovi dobijaju najbolje:** mikser u pokretnom zarezu, dithering do stvarne dubine bita čipa, softverska jačina kad je čip nema, preračunavanje frekvencije sa dvostrukim nadsemplovanjem samo kad treba; Sound Blaster 16 u starom računaru svira u svom najboljem režimu, 16 bita 44,1 kHz stereo, Raspberry Pi 5 preko HDMI-ja ili USB DAC-a.
- **Retro zvučni režimi kao endžini, ne kao drajveri:** „Paula režim” za MOD muziku (iz specifikacije) i čip endžini HippoPlayera (M1) rade softverski na svakoj kartici.
- **Jedna jačina i jedan panel:** Podešavanja › Zvuk pokazuju karticu, režim u kom radi (*24 bita, 96 kHz, stereo, Svakodnevni*), jačinu svakog programa i probni ton; medijski tasteri i muzički vidžet ([WIDGETS.sr.md](WIDGETS.sr.md), W3) upravljaju istom jačinom.
- **Neo DOS:** `AUDIO` nabraja kartice i aktivni režim; `AUDIO TEST`, `VOLUME`; rukovalac `AUDIO:` za skripte (`COPY pesma.wav AUDIO:`), na AHI način.

### Inspirisano

- Inspirisano: Amiga AHI, Audio Hardware Interface (Martin Blom, Amiga, 1996), ALSA (Linux, 1998), PipeWire (Wim Taymans, Linux, 2017), JACK (Linux, 2002) za studijski put sa malim kašnjenjem, Sound Blaster 16 (Creative Labs, 1992) kao najslabiji čip koji mora dobro da posluži.

### Koraci kodiranja 331 i 332 (oko 7 čovek-meseci)

| Korak | Šta |
| --- | --- |
| 331 | Jezgro Sonic Weapona: HDA, AC'97, USB Audio Class i HDMI zvuk preko Linux domena drajvera i ALSA; PipeWire kao zvučni server; Neo zvučni API; prepoznavanje kartice i njenog najboljeg režima; profili Svakodnevni i Studio; prepoznavanje utikača |
| 332 | Profesionalne kartice (višekanalni USB/PCIe, profil za profesionalni zvuk, malo kašnjenje), Sound Blaster 16 i stari čipovi, Bluetooth A2DP i LE Audio, mikser u pokretnom zarezu sa ditheringom, Podešavanja › Zvuk, `AUDIO` i `AUDIO:` u Neo DOS-u, testovi na Threadripper računaru (HDA na ploči, HDMI sa Arc B580) |

Ovo je korak 1 redosleda ispod, zvučni drajver i zvučni server koji treba svemu ostalom. Muzički vidžet i medijski tasteri (koraci 325 do 330) su u [WIDGETS.sr.md](WIDGETS.sr.md).

**Demo i video (planirano):** prikazano u demou *Vidžet režim* (Podešavanja › Zvuk i red sa režimom), video na sledećem render miljokazu.

**Skinovi i vizuelizacije iz tema (dodato 29. novembra 2026):** svaka tema može da da skin Gramofonu i da donese jednu vizuelizaciju u svom stilu (Boing za Platinum, Paula osciloskop za Workbench, Pruge na ivici za Spectrum i tako dalje); vidi se u Gramofonu, Koncertnom režimu i muzičkom vidžetu. Ceo spisak u [WIDGETS.sr.md](WIDGETS.sr.md), W4.

## M9: skinovi i jedna vizuelizacija po temi (dodato 30. novembra 2026)

Svaka tema sada može da da skin Gramofonu (i Satu, Kalkulatoru, Meraču, Neo DOS-u i traci alata Ormara) i **jednu svoju vizuelizaciju** za prikaz plejera i Koncertni režim, pored projectM preseta: Parne orgulje (Mesingana radionica), Piratski signal (Anarho), Platinasta loptica (Neo Srebro), Copper trake (Workbench), Pruge okvira (Spectrum) i druge. Gramofon dobija i **Stanicu**, lokalni strim za kućnu, školsku ili klupsku mrežu. Koraci 1042 i 1046; vidi [RETROFUTURE.sr.md](RETROFUTURE.sr.md), odeljci 4.5 i 5.

## M10: Talas (Wave), režim Uredi u Gramofonu (dodato 17. decembra 2026, korak 867)

Vlasnik je tražio (17. decembar 2026) centralni audio urednik **zasnovan na Audacity-ju**, uz *„nešto pametno što su imali Cool Edit, WaveLab i Sound Forge”*. Po pravilu *prvo proširi program, pa dodaj novi* to **nije nov program**: to je režim **Uredi** u Gramofonu, pored Biblioteke, Produkcije i Diska. Posao radi Audacity jezgro (GPL-2.0 ili novija, proveriti); Neo dodaje Neo Kit prozor, menije i ideje ispod. Korak 867: jezgro u 1.0 (2 č-m), „pametni” alati u 1.1 (1,5 č-m). Danas Talas radi na našoj `neo-wave.library`; korak **1339** (1.1, 2 č-m, usvojeno 24. decembra 2026) stavlja Audacity motor iza njega za više traka, dugačke fajlove u punom kvalitetu, više formata, celu biblioteku efekata, Nyquist, LV2 i VST3, alate za popravku, spektralno uređivanje i neograničeno poništavanje, a `neo-wave` ostaje brzi nativni put.

### Šta uzimamo od klasika

| Ideja | Šta radi u Talasu | Inspirisano (izvor, platforma, godina) | Verzija |
| --- | --- | --- | --- |
| Pregled efekta uživo | Čuješ efekat dok okrećeš dugmad, pre *Primeni*; dugme za zaobilaženje | Sound Forge (Sonic Foundry, Windows, 1993) | 1.0 |
| Rad u pozadini | Dugi efekti i snimanje idu u pozadini sa trakom napretka; ti i dalje slušaš i uređuješ drugde | Cool Edit (Syntrillium, Windows, 1996, proveriti) | 1.0 |
| Seci na nultom prolazu, skini tišinu | Rezovi padaju na nulti prolaz (bez klikova); *Skini tišinu* na početku i kraju | Sound Forge (1993) | 1.0 |
| Utišavanja sa krivama | Utišavanje i pojačavanje, pretapanje, sa linearnom, logaritamskom i S krivom nacrtanom preko talasa | Sound Forge (1993); Cool Edit (1996) | 1.0 |
| Markeri i regioni | Markeri i imenovani regioni u listi; *Sačuvaj svaki region kao fajl* (dug snimak se seče u pesme) | lista regiona u Sound Forge-u (1990-e); WaveLab (Steinberg, Windows, 1995) | 1.0 |
| Spektralni prikaz i spektralna popravka | Talas se prebaci u spektrogram, izabereš kašalj, zvižduk ili zvono telefona po vremenu i frekvenciji i ukloniš ga | spektralni prikaz u Cool Edit-u (Syntrillium, 1996, proveriti); spektralno uređivanje u Adobe Audition-u (2000-e, proveriti) | 1.1 |
| Otisak šuma | Izabereš nekoliko sekundi čistog šuma, *Nauči šum*, pa ga ukloniš iz celog fajla | uklanjanje šuma u Cool Edit-u (1996, proveriti) | 1.0 (Audacity to već ima) |
| Restauracija | Uklanjanje klikova, pucketanja i krčanja sa ploča i kaseta, filter brujanja 50 Hz (Evropa) i 60 Hz | Sound Forge Noise Reduction dodatak (1990-e); restauracija u WaveLab-u (proveriti) | 1.1 |
| Pametna glasnoća | Normalizacija po glasnoći, ne samo po vrhu: ciljevi EBU R128 i LUFS (predlošci za striming, radio, podkast), granica true peak; merač glasnoće | WaveLab (Steinberg, od 2000-ih, proveriti); EBU R128 (2010) | 1.1 |
| Lanac za mastering | Lanac efekata sačuvan kao predložak (EQ, kompresor, limiter, dither) i primenjen na bilo koji fajl | Sound Forge Plug-in Chainer (1990-e); WaveLab Master Section | 1.1 |
| Obrada više fajlova | Lanac, konverzija formata ili glasnoća na celoj fascikli; i kao Neo DOS `WAVE BATCH <fascikla> CHAIN=<predložak>` | Sound Forge Batch Converter; WaveLab Batch Processor (proveriti) | 1.1 |
| Montaža za disk | Redosled pesama, pauze i pretapanja, pa snimanje audio CD-a ili slike diska kroz korak 869 | WaveLab Audio Montage (Steinberg, 2000-e) | 1.1, posle 869 |
| Olovka | Ručno precrtaš jedan klik na zumu do semplova | Cool Edit i Sound Forge (1990-e) | 1.0 (Audacity to već ima) |
| Makroi | Ono što si uradio snimi se kao Neo BASIC makro (`neo-basic.library`, korak 865, 1.0) | skriptovanje u Sound Forge-u (2000-e); Cool Edit skripte (1990-e, proveriti) | 1.1 |

### Prenos zvuka između režima Gramofona (dodato 17. decembra 2026, deo koraka 867)

Do sada je razmenu imala samo Produkcija (M6: MIDI portovi i zajednička Stems fascikla). Sa režimom Uredi sva četiri režima dele jedan put, pa se ništa ne kopira ručno:

| Odakle › kuda | Kako | Šta biva sa fajlom |
| --- | --- | --- |
| Biblioteka › Uredi | desni klik na pesmu › *Uredi u Talasu*, ili prevlačenje na karticu Uredi | Talas otvara original; *Sačuvaj* piše novu verziju pored njega (Vremeplov čuva staru), *Sačuvaj kao* pravi kopiju |
| Disk › Biblioteka ili Uredi | *Presnimi u Biblioteku* (sigurno presnimavanje, korak 869), pa *Uredi*; ili presnimavanje pravo u Uredi | FLAC u Biblioteci, sa imenima i omotom diska |
| Uredi › Produkcija | *Pošalji u Produkciju*: izbor ili ceo fajl ulazi kao sempl ili stem | veza u projektu, ne kopija; `SAMPLES:` i Stems fascikla iz M6 su isto mesto |
| Produkcija › Uredi | desni klik na sempl ili izvezen stem › *Uredi u Talasu*; posle snimanja Produkcija ga ponovo učita | jedan fajl, koriste ga oba |
| Uredi ili Produkcija › Biblioteka | *Dodaj u Biblioteku* (izvoz sa predloškom glasnoće, pametni alati 867) | nova pesma u Biblioteci sa oznakama |
| Biblioteka, Uredi ili Produkcija › Disk | *Dodaj u montažu diska* (montaža kao u WaveLab-u, pa snimanje kroz korak 869) | montaža samo pokazuje na fajlove do snimanja |

Ispod svega: jedna **zajednička lista isečaka** (Gramofon › *Isečci*, i panel u svakom režimu) drži poslednjih 50 izbora i fajlova; prevlačenje između režima i u druge programe (NeoFilm, Pero, Pismo) ide kroz sistemske Isečke (koraci 215 do 221) i Smart Drop. Fajlovi se u Gramofonu nikad ne dupliraju: svaki režim pokazuje na isti fajl na disku, kopija nastaje samo na *Sačuvaj kao* ili pri izvozu. Neo DOS: `GRAMOPHONE SEND <fajl> TO EDIT|PRODUCTION|LIBRARY|DISC`.

### Vraćamo Audacity-ju

Isto pravilo upstream-a kao za GIMP, Inkscape i Kdenlive (koraci 787 i 788, [UPSTREAM.sr.md](UPSTREAM.sr.md)): prvo Neo dodaci za Audacity (Nyquist dodaci, makroi, predlošci), ono što oni ne mogu ide Audacity-ju kao zakrpa, fork samo ako odbiju. O programu u Talasu kaže *Napravljeno na Audacity-ju (GPL), Neo dodaci: n, prihvaćeno upstream: n*.

### Šta preskačemo

| Ideja | Zašto |
| --- | --- |
| Miksovanje više traka u uredniku (Cool Edit Pro, 1997) | To je režim Produkcija u Gramofonu i Neo Studio u 1.2; Talas ostaje urednik jednog fajla |
| Video traka i pravljenje DVD-a (Sound Forge) | Video pripada NeoFilm-u, diskovi koraku 869 |
| Zatvoreni formati dodataka na prvom mestu | Prvo LV2 i CLAP, LADSPA za stare efekte; VST3 tek kad se proveri licenca |
| „AI” restauracija u oblaku | Nema oblaka kompanije u Neo-u; lokalni otvoreni model može da dođe uz Neo asistenta u 1.2 |

**Meni:** pull-down Gramofon › Režim › Uredi; desni klik na zvučni fajl › *Uredi u Talasu*; start meni › Muzika › Talas. **Neo DOS:** `TALAS <fajl>` (EN `WAVE`), `WAVE BATCH`. **Srpski aspekt:** predlošci glasnoće za RTS i Radio Beograd (standard EBU R128 koji prati srpski emiter, proveriti), meniji latinicom i ćirilicom, i vodič *Iseci kasetu u pesme* za porodične kasete iz jugoslovenskih godina.

**Kod (17. decembar 2026, prvi deo 867 i prvi kod 871 i 872, pomereno napred):** `user/neo-wave` (`neo-wave.library`) i Neo DOS `TALAS` (`WAVE`): otvara WAV (8 do 32 bita, mono ili stereo, bilo koja brzina) u 16-bitni mono na 24 kHz, za sada 20 sekundi; VIEW, PLAY (kroz poziv kernela 40), CUT, KEEP, SILENCE, FADE IN/OUT sa linearnom, log i S krivom, GAIN, NORMALIZE, REVERSE, ECHO, TRIM tišine, jedan UNDO, SAVE; rezovi padaju na prolaz kroz nulu. `RITAM` (Ritam 8, osam glasova napravljenih iz ničega) i `KISELINA` (Kiselina 3, testera kroz rezonantni filter sa akcentom i klizanjem) pišu u isti zvuk; oba imena su radna. `SAMPLES LIST | MAKE | <ime>`: dvanaest CC0 zvukova koje prave ovi sintisajzeri u `SAMPLES:` (DH0:samples/) sa CREDITS.txt. Meni Prikaz › Gramofon › *Uredi zvuk (Talas)* i *Ritam 8*. Još ne: Audacity motor i prozor Gramofona (sa Linux kutijom), FLAC/OGG/MP3/AIFF/8SVX, markeri, spektar, snimljeni semplovi (ljudski glasovi, srpski uzvici).


**Kod (17. decembar 2026, drugi deo 867):** markeri i regioni (`TALAS MARK <ime> <mesto>`, `TALAS REGION <ime> <od> <do>`, `TALAS MARKS`, `TALAS UNMARK <ime>|ALL`), čuvaju se u WAV-ovim delovima `cue ` i `LIST`/`adtl`, pa ih čitaju i Audacity, Sound Forge, WaveLab i Reaper; prate CUT, KEEP, TRIM i REVERSE, a svako mesto može biti ime markera (`TALAS PLAY strofa`, `TALAS CUT drop drop.end`). `TALAS SPLIT <fascikla/>` snima svaki region kao poseban fajl. **Pregled uživo**: `TALAS TRY <efekat> [AT od do | AT region]` pušta efekat na kopiji od najviše pet sekundi i ništa ne menja, `TALAS BYPASS` pušta isti deo bez njega, `TALAS APPLY` ga stavlja na ceo zvuk. **Rad na mnogo fajlova**: `TALAS BATCH <šablon> <efekat>` pušta efekat na svaki WAV koji šablon nađe, sa trakom napretka, u fasciklu `talas/` pored njih; otvoreni zvuk se skloni (TALAS UNDO ga vraća). Padajući meni Prikaz › Gramofon › *Markeri i regioni (Talas)*. Još ne: pravi rad u pozadini dok i dalje uređuješ (traži prozor Gramofona i drugu nit; danas BATCH pokazuje napredak i čekaš), pregled dok se dugme okreće (prozor), markeri u prikazu talasa.

## M11: Produkcija kao mini DAW (dodato 17. decembra 2026, koraci 885 do 888)

U poređenju sa FL Studiom, Produkcija je bila jaka u retro i pametnom delu (treker, Amiga formati, bitmejker sa lokalnim modelom, 808/303), a slaba u klasičnom DAW delu. Vlasnik je izabrao *„mini DAW”*: piano roll, aranžman sa automatizacijom, mikser sa dodacima, mapu zvuka i otvorenu razmenu projekata, na jezgru LMMS-a, u Gramofonu, po pravilu upstream-a. Koraci i procene: [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), 885 do 888. Veći pro delovi usvojeni su istog dana (*„Da, upiši sve”*): snimanje više traka na Ardour-u (889), paket instrumenata i efekata (890), kontroleri i Ableton Link (891) u 1.1, lokalno razdvajanje stemova i alati za tempo (892), note i DJ (893) u 1.2.

| | Produkcija posle 885 do 888 | FL Studio |
| --- | --- | --- |
| Piano roll, paterni, playlist sa automatizacijom | da (885) | da |
| Mikser sa efektima i sendovima | da (886) | da |
| Dodaci | LV2, CLAP, VST3 (886) | VST, sopstveni |
| Treker, MOD/XM/IT, Amiga osećaj | da | ne |
| Ritam iz opisa, lokalni model | da (M4) | ne |
| Audio urednik | Talas (867) | Edison |
| Cena i otvorenost | besplatno, GPL, bez oblaka | plaćeno, zatvoreno |

**Kodirano, prvi deo (runda 91, 31. decembar 2026):** Produkcija je Neo program sa svojim zvukom (`neo-studio.library`), ne LMMS; četiri trake, paterni, pesma do 64 takta, automatizacija jačine, mikser, izvoz WAV, traka i MIDI, uvoz MIDI. Dodaci i audio klipovi čekaju Linux kutiju. Uputstvo: [manual/PRODUCTION.sr.md](manual/PRODUCTION.sr.md).

**Sonic Catcher, prvi deo (runda 92, 31. decembar 2026):** `UHVATI` snima sa mikrofona i linijskog ulaza zvučne karte i sa USB mikrofona, 48 kHz stereo ili 24 kHz mono, 16 bita. Neo sluša samo dok je prozor otvoren ili dok komanda snima. Uputstvo: [manual/CATCHER.sr.md](manual/CATCHER.sr.md).

## M12: Hi-Fi linija, MP3, vizualizeri i birač fascikli (dodato 30. decembra 2026)

**Novo ime** (vlasnik na kartici, 30. decembar 2026: *„Hi Fi Sound Box + Sonic Catcher"*): program za muziku se sada zove **Hi Fi Sound Box** (`SOUNDBOX`; `GRAMOFON` ostaje kao staro ime), a deo za snimanje, snimanje više traka i mikrofon (889, 1475), biće **Sonic Catcher**. Talas ostaje režim za uređivanje. Stariji delovi ovog fajla još kažu Gramofon.

Vlasnik (27. decembar 2026): *"Gde je selektor fajlova? Sada pušta WAV; kada se očekuje MP3 i vizualizeri? Ponuditi alt skin gramofona kao hi-fi linije, gramofon da ostane samo za Roots."*

| Šta | Kako | Neo DOS |
| --- | --- | --- |
| **Hi-Fi linija** | podrazumevana koža u svakom izgledu osim Korenja: crno-srebrni prednji panel, ćilibarni displej sa pesmom i vremenom, dve trake nivoa, vizualizer u svom prozoru; pločica na stolu prati (mali uređaj sa displejom) | `GRAMOFON SKIN HIFI`, `GRAMOFON SKIN LOOK` (Korenje: gramofon, ostali Hi-Fi) |
| **MP3** | MPEG-1 i 2 Layer III, CBR i VBR (Xing/Info), ID3 oznake se preskaču, meša se u 24 kHz kao WAV; 5 sekundi napred i nazad, pamti mesto | `neo-wave.library` `mp3` (dekoder: nanomp3-core, bezbedan Rust port minimp3-a, u stablu) |
| **Vizualizeri** | **V** menja: disk (Hi-Fi: displej), spektar (16 traka, 60 Hz do 9,6 kHz, LED boje), talas (osciloskop) onoga što se sada čuje; pamti se u `ENVARC:gramvis` | — |
| **Birač fascikli** | **O** ili dugme *O fascikla…*: *Pusti ovu*, gore, diskovi, fascikle sa brojem pesama | `GRAMOFON <fascikla>` kao ranije |

FLAC, OGG i Opus su stigli sa korakom 1531 (runda 103). Još ne: CD uređaj, liste pesama preko više fascikli. Inspirisano: Winamp (1997), AmigaAMP (1999), ASL birač (1990), hi-fi linije 1980-ih (i Gorenjeva hi-fi linija).

## M13: tvoja muzika sa svih strana, i rupe u lokalnom puštanju (usvojeno 31. decembra 2026, koraci 1530 do 1551)

Vlasnik (31. decembar 2026) je pitao kako Hi Fi Sound Box može bolje da radi sa izvorima na mreži koje ljudi već koriste, i da se zatvori svaka rupa u lokalnom puštanju. Cela tabela od 22 koraka, procene i pravne napomene su u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) (*Tvoja muzika sa svih strana*). Ukratko:

| Rupa ili izvor | Danas u main-u | Korak | Verzija | Oko |
| --- | --- | --- | --- | --- |
| Kvalitet zvuka | **kodirano, prvi deo (runda 103)**; ranije: 16 bita mono, 24 kHz | 1530 pun stereo na frekvenciji fajla | 1.0 | 1,5 č-m |
| FLAC, Ogg, Opus | **kodirano, prvi deo (runda 103)** | 1531 | 1.0 | 2 č-m |
| AAC, ALAC, AIFF, WavPack, DSD | još ne (patente za AAC proveriti) | 1532 | 1.1 | 1 č-m |
| Oznake i omoti | ID3 se preskače | 1533 (sa popravkom starih srpskih kodnih strana), 1535 uređivač i traženje po zvuku | 1.0, 1.1 | 3 č-m |
| Biblioteka | jedna fascikla, do 40 pesama | 1534 | 1.0 | 2 č-m |
| Liste i red za puštanje | nema preko više fascikli | 1536 | 1.0 | 1 č-m |
| Pauza i nastavak posle restarta | jedno mesto u `ENVARC:gramplace` | 1537 ceo red, mesto po knjizi i epizodi | 1.0 | 0,5 č-m |
| Uvoz sa USB-a, plejera, telefona | samo fascikla na `USB0:` | 1538 uvoz i *stik za kola*, 1539 usklađivanje | 1.0, 1.1 | 2 č-m |
| Ekvilajzer, slušalice, audio knjige | nema | 1540, 1541 | 1.0 | 1,5 č-m |
| Svoj server, NAS, kućna mreža | nema | 1542 OpenSubsonic i Jellyfin, 1543 SMB/NFS/WebDAV, UPnP, MPD daljinski | 1.1 | 3,5 č-m |
| Radio i podkasti | planirano u 315 i 1346 | 1544 radio na Mapi, 1545 OPML i Podcast Index, 1546 usklađivanje sa telefonom | 1.0, 1.1 | 2,5 č-m |
| Besplatna i legalna muzika | nema | 1547 Jamendo, FMA, Internet Archive, Musopen, kupovine sa Bandcamp-a | 1.1 | 1,5 č-m |
| Striming servisi | nema | 1548 istorija, 1549 liste iz izvoza podataka servisa, 1550 zvanični programi sa Neo mini plejerom i tasterima (MPRIS) | 1.1 | 4 č-m |
| Telefon svira kroz Neo | nema | 1551 AirPlay prijemnik i Bluetooth zvučnik | 1.2 | 1,5 č-m |

**Nije moguće, i zašto:** Spotify, Apple Music, Tidal, Deezer, Amazon i YouTube Music ne mogu da sviraju unutar Hi Fi Sound Box-a. Spotify Web API u razvojnom režimu služi najviše 5 korisnika sa Premium-om (od februara 2026), a širi pristup traži firmu sa 250 000 korisnika mesečno; svaki servis štiti cele pesme DRM-om (Widevine, FairPlay), a probijanje je zaobilaženje zaštite (ZASP čl. 208, EU 2001/29 čl. 6). Nezvanični klijenti (librespot) i programi za preuzimanje sa YouTube-a krše uslove servisa i ne isporučuju se. Neo umesto toga radi sa korisnikovim izvozom podataka, zvaničnim programima u Linux kutiji i otvorenim servisima. **Ukupno: 1.0 +12 č-m, 1.1 +14 č-m, 1.2 +1,5 č-m, svega 27,5 č-m (procena).**

## Redosled

1. Zvučni drajver i zvučni server: Sonic Weapon, M8, koraci 331 i 332 (sve ispod traži zvuk).
2. M1 HippoPlayer u Gramofonu, prvi čujan rezultat.
3. Mreža, Linux box, zatim M2 qBittorrent.
4. M3 Hydrogen, M5 treker, M6 razmena, pa M4 beatmaker.
5. M7 Disk režim (koraci 310 do 315); deo za fajlove i radio može da počne odmah posle koraka 2.

## Zvuk po nivou: SB16, AWE32, AWE64 / EAX / 5.1

Zahtevi za zvuk koriste imena Sound Blaster kartica kao meru onoga što čujete: **Minimum** = nivo SB16 (16-bitni stereo, 44,1 kHz, softverski MIDI), **Optimalno** = nivo AWE32 (wavetable u stilu EMU8000, 32 glasa, SoundFontovi, reverb i chorus; AWE32 nije imao EAX), **Maksimum** = nivo AWE64 / EAX / 5.1 (64+ glasova, sobe u stilu EAX-a preko OpenAL Soft, 5.1/7.1, malo kašnjenje). Sve ide kroz Sonic Weapon na bilo kom savremenom čipu; ISA kartice se samo emuliraju u Arkadi (DOSBox, 86Box). Šta je svaka kartica zaista imala, i **izvorni ASIO** (ASIO 2 interfejs ugrađen u Sonic Weapon, koraci 1048–1050), su u [REQUIREMENTS.sr.md](REQUIREMENTS.sr.md#3-zvuk-šta-ovde-znače-imena-sound-blaster-kartica).

## Otvorena pitanja

- Koji Neo zvučni API vide programi u Linux boxu (kompatibilan sa PipeWire-om, kako piše u specifikaciji)?
- Graditi jezgro HippoPlayer-a nativno na Neo-u ili ga trajno držati u Linux boxu?
- Koncertni režim na televizoru: tasteri daljinskog preko HDMI-CEC kroz grafički drajver ili USB CEC adapter?
- Koji model i koliko velik za M4 na običnom procesoru (od Raspberry Pi 5 do Ryzen 5 3600)?

## Konceptni hardver (odvojeno)

> Zvučni čip na konceptnim računarima (Neo 500, 2000, 4000, NeoPocket; konceptni hardver, nije potreban) samo bi ubrzao ove programe ([CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md)).

## Stanje, 10. decembar 2026 (korak 331, prvi deo)

`SOUND` pokazuje najbolji režim koji konverteri dele i da li je nešto uključeno u priključak; `SOUND STUDIO` svira u najboljem režimu (zasad do 96 kHz, 24 bita), `SOUND EVERYDAY` u 48 kHz, 16 bita; izbor se čuva u `ENVARC:sound`.
