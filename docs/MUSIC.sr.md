# Muzika i svakodnevni programi: HippoPlayer, qBittorrent, Hydrogen, trekeri, Neo CD plejer

[English](MUSIC.md) · **Srpski** · Plan, 27. novembar 2026, dopunjeno 29. novembra 2026.

Odluke vlasnika projekta, uz ono što svaka traži da bi mogla da počne. Licence su kako su nađene 27. novembra 2026. i pre ubacivanja bilo kog koda moraju ponovo da se pročitaju u fajlovima samog projekta. NBPOS je GPLv3 ili novija; program pod drugom licencom ide kao **poseban program** (pravilo je u [AMIGA.sr.md](AMIGA.sr.md)).

**Obim: svih sedam stavki je [lite].** Nijedna ne traži Neo hardver; rade na običnim x86_64 i ARM računarima, prvo preko Flatpaka u Linux boxu, kasnije izvorno gde se isplati. qBittorrent je i način na koji Gramofon i treker preuzimaju velike slobodne muzičke zbirke, kao što su albumi pod Creative Commons licencom i arhive modula, a Brava ga ograničava na folder za preuzimanje.

| # | Stavka | Licenca (proveriti ponovo) | Plan | Prvo treba |
| --- | --- | --- | --- | --- |
| M1 | **HippoPlayer** kao audio engine za Gramofon | MIT i Apache prema Arch paketu; dodaci poput UADE imaju svoje licence | Uzima se jezgro plejera i njegovi dodaci za Amiga, C64 i čip formate. Neo-ov Gramofon zamenjuje njegov Qt prozor. Uklapa se u „Paula režim” za MOD muziku iz specifikacije | Zvučni drajver i softverski mikser; Linux box dok jezgro ne bude građeno nativno |
| M2 | **qBittorrent** kao torrent aplikacija | GPL, verziju proveriti | Qt program, pa radi u Linux boxu. Brava mu daje mrežu i jedan folder za preuzimanje (Sanduče), ništa drugo | Mrežni stek, Linux box, Brava |
| M3 | **Hydrogen** bubnjarska mašina | GPL-2.0 ili novija | Poseban program u Linux boxu, zvuk preko Neo zvučnog servera | Zvučni server, Linux box |
| M4 | **Beatmaker sa jezičkim modelom** | biće izabrano | Lokalni model (bez oblaka) piše bubnjarske obrasce iz tekstualnog opisa i predaje ih Hydrogenu kao fajl pesme ili MIDI. Uvek prvo pregled, uvek može da se poništi. Na Lite-u radi na procesoru sa malim modelom | M3, okruženje za lokalne modele (treba i za Pitaj Neo) |
| M5 | **Treker** (OpenMPT sa mogućnostima Schism Trackera i MilkyTrackera) | OpenMPT BSD-3-Clause; Schism i MilkyTracker GPL (proveriti) | **Odlučeno 27. novembra 2026: Neo treker**, građen na libopenmpt, koji dodaje Schism-ov i MilkyTracker-ov rad sa tastature i mogućnosti. OpenMPT radi samo na Windowsu; pokretanje u Windows boxu ostaje opciona rezerva | Zvučni server, MIDI portovi |
| M6 | **Uzajamna razmena** trekera, Hydrogena i beatmakera | n/a | Živi MIDI između programa preko imenovanih Exec-N portova (`midi.*`, plus USB MIDI uređaji). Stemovi kao WAV fajlovi: svaki program izvozi u jedan zajednički folder Stemovi, ostali odmah vide novi fajl (okidač u Ormaru) i mogu da ga uvezu | M3 i M5, portovi za poruke (gotovo) |
| M7 | **Disk režim, Neo CD plejer** (režim Gramofona, ne nov program) | libcdio GPL-3.0 ili novija, GStreamer LGPL (proveriti) | Audio CD, fajlovi, internet radio i podkasti sa izgledom plejera na 3DO-u i CDTV/CD32: disk koji se vrti, omot koji se sam nađe, Koncertni režim, snimanje u biblioteku; vidi ispod | Zvučni server, USB mass storage, Neo Kit |

**Od 28. novembra 2026** bitmejker (M4) i treker (M5) nisu zasebni programi: nalaze se u režimu **Produkcija** u Gramofonu, po pravilu *prvo proširi program, pa dodaj novi* ([MORE-IN-EACH.sr.md](MORE-IN-EACH.sr.md), E4).

## M7: Disk režim, Neo CD plejer (dodato 29. novembra 2026)

**Odluka vlasnika projekta, 29. novembar 2026:** CD plejer koji izgleda kao plejeri na 3DO-u i na Amigi CDTV i CD32, a ume sve ono što te mašine nikad nisu umele. Po pravilu *prvo proširi program, pa dodaj novi* to **nije nov program**: to je režim **Disk** u Gramofonu, pored Biblioteke i Produkcije. Ubaciš CD i Gramofon se otvori na njemu. **[lite]**: treba mu običan USB ili SATA optički uređaj, ili nikakav (slike diska i fajlovi sviraju isto); ništa ne traži Neo hardver.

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

## Redosled

1. Zvučni drajver i zvučni server (sve ispod traži zvuk).
2. M1 HippoPlayer u Gramofonu, prvi čujan rezultat.
3. Mreža, Linux box, zatim M2 qBittorrent.
4. M3 Hydrogen, M5 treker, M6 razmena, pa M4 beatmaker.
5. M7 Disk režim (koraci 310 do 315); deo za fajlove i radio može da počne odmah posle koraka 2.

## Zvuk po nivou: SB16, AWE32, AWE64 / EAX / 5.1

Zahtevi za zvuk koriste imena Sound Blaster kartica kao meru onoga što čujete: **Minimum** = nivo SB16 (16-bitni stereo, 44,1 kHz, softverski MIDI), **Optimalno** = nivo AWE32 (wavetable u stilu EMU8000, 32 glasa, SoundFontovi, reverb i chorus; AWE32 nije imao EAX), **Maksimum** = nivo AWE64 / EAX / 5.1 (64+ glasova, sobe u stilu EAX-a preko OpenAL Soft, 5.1/7.1, malo kašnjenje). Sve ide kroz Sonic Weapon na bilo kom savremenom čipu; ISA kartice se samo emuliraju u Arkadi (DOSBox, 86Box). Šta je svaka kartica zaista imala, i **izvorni ASIO** (ASIO 2 interfejs ugrađen u Sonic Weapon, koraci 420–422), su u [REQUIREMENTS.sr.md](REQUIREMENTS.sr.md#3-zvuk-šta-ovde-znače-imena-sound-blaster-kartica).

## Otvorena pitanja

- Koji Neo zvučni API vide programi u Linux boxu (kompatibilan sa PipeWire-om, kako piše u specifikaciji)?
- Graditi jezgro HippoPlayer-a nativno na Neo-u ili ga trajno držati u Linux boxu?
- Koncertni režim na televizoru: tasteri daljinskog preko HDMI-CEC kroz grafički drajver ili USB CEC adapter?
- Koji model i koliko velik za M4 na običnom procesoru (od Raspberry Pi 5 do Ryzen 5 3600)?

## Konceptni hardver (odvojeno)

> Zvučni čip na konceptnim računarima (Neo 500, 2000, 4000, NeoPocket; konceptni hardver, nije potreban) samo bi ubrzao ove programe ([CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md)).
