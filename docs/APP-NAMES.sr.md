# Imena programa i zasluge: na čemu je koji program zasnovan

[English](APP-NAMES.md) · **Srpski** · Pravilo, 27. novembar 2026.

## Pravilo

1. **Jednostavna imena.** Program nosi kratko, svakodnevno ime (Pero, Ormar, Album), ne ime izvornog projekta.
2. **Reći na čemu je zasnovan.** Gde god se program predstavlja, navodi se i njegova osnova:
   - **Splash ekran:** Neo ime i jedan sitan red, na primer „zasnovano na LibreOffice Writer-u”.
   - **O programu:** osnovni program i njegova verzija, licenca, veza do izvornog koda i šta je Neo promenio.
   - **Pomoć:** prva strana je „Na čemu je ovaj program zasnovan”, sa istim podacima i zahvalnošću autorima.
   - **Dokumentacija i stavka u Riznici:** isti red, istim rečima.
3. **Tuđi programi koji se ne grade iznova zadržavaju svoje ime** (na primer Wesnoth, Hydrogen). I oni dobijaju red „zasnovano na”, napisan kao „napravio”.
4. Zasluge stoje u jednom fajlu po programu (`CREDITS`), a sva četiri mesta ga čitaju, pa se ne mogu razilaziti.
5. Program pod drugom licencom je poseban program (vidi [AMIGA.sr.md](AMIGA.sr.md)); tekst njegove licence prikazuje se u „O programu”.

**Naši programi, ne čisti** (vlasnik, 17. decembar 2026): gde Neo ima svoj izmenjeni program, Riznica, Instaler, start meni i promocija nude samo Neo verziju, nikad čist upstream program pored nje; osnova se i dalje navodi i zahvaljuje joj se. Šta svaki dodaje i zašto je lakše: [UPSTREAM.sr.md](UPSTREAM.sr.md).

## Imena

Preuzeto iz specifikacije; redovi od NeoFilm-a naniže su dopune iz novembra 2026. NeoFilm i NeoPhoto su se do 4. decembra 2026. zvali FilmCraft i PhotoCraft ([CREATIVE-APPS.sr.md](CREATIVE-APPS.sr.md), Imena).

| Neo ime | Radi | Zasnovano na |
| --- | --- | --- |
| Ormar | fajlovi | Haiku Tracker, libarchive, GVfs |
| Putnik (ranije radno ime Vidik; ime odlučeno 17. decembra 2026, inspirisano Voyager-om, Amiga, 1997) | veb | WPE WebKit, delovi Epiphany-ja |
| Pismo | pošta: HTML pisanje, šabloni, pregled priloga, pravila (raniji radni naziv Golub; inspirisano sa YAM, Amiga 1995, i Iris, MorphOS) | jezgro Geary-ja, lettre, Sequoia-PGP (vidi [WRITE-SEND-TALK.sr.md](WRITE-SEND-TALK.sr.md)) |
| Pero | tekst: režimi običan tekst, Markdown i HTML; izvoz HTML, PDF, EPUB; pošalji kao mejl | Neo-ov sopstveni program (ne jezgro LibreOffice-a): sopstveni čitač i pisač DOCX, ODT i RTF u Rust-u od 1.0 (korak 766), pulldown-cmark, WPE WebKit; *Otvori u LibreOffice-u* za teške slučajeve (vidi [WRITE-SEND-TALK.sr.md](WRITE-SEND-TALK.sr.md)) |
| Abakus | tabele | LibreOffice Calc (Neo GUI preko LibreOfficeKit-a u 1.1; prvo Neo lice LibreOffice-a, korak 1090) |
| Platno, Pozornica | crtanje, prezentacije | LibreOffice Draw, Impress |
| Listaj | PDF, EPUB, MOBI, stripovi; beleške u PDF-u, spajanje i deljenje; polica | Poppler, Foliate, qpdf |
| Album | pregled i organizacija slika | gThumb, sa Neo Kit interfejsom |
| Gramofon | muzika: čista biblioteka sa žanrovskim kantama, vizualizacije i skinovi | GStreamer, HippoPlayer, projectM; Disk režim (Neo CD plejer) sa libcdio (vidi [MUSIC.sr.md](MUSIC.sr.md), M7) |
| Bioskop | video | mpv |
| Talas | audio editor | motor Audacity-ja |
| Rokovnik | beleške, kalendar | Evolution Data Server, CalDAV |
| Ključar | lozinke | KeePassXC format |
| Arkada | igre, retro | RetroArch, libretro, MAME, DOSBox, ScummVM, FS-UAE |
| Neo BASIC | prvi programi | jezgro SmallBASIC-a, prošireno idejama iz SuperBASIC-a, Toolkit II, NextBASIC-a i BASIC-a 65 ([NEO-BASIC.sr.md](NEO-BASIC.sr.md)) |
| Vremeplov (bio Čuvar, pa DeLorean u planu) | rezervne kopije i vraćanje ([BACKUP.sr.md](BACKUP.sr.md)) | tar i zstd, PAR2, Btrfs snimci; ideje iz Amiga Backup 3 i Time Machine-a |
| NeoFilm | video montaža, podrazumevani video program: proksiji, FFV1 original, AV1 objava, hardversko kodiranje (vidi [CREATIVE-APPS.sr.md](CREATIVE-APPS.sr.md)) | Kdenlive i MLT, FFmpeg (kasnije Neo Kit interfejs) |
| NeoPhoto | obrada slika i crtanje | GIMP i Inkscape (kasnije Neo Kit interfejs) |
| Treker (sada režim Gramofona) | muzika u modulima, u režimu Produkcija u Gramofonu, ne zaseban program od 28. novembra 2026 ([MORE-IN-EACH.sr.md](MORE-IN-EACH.sr.md)) | libopenmpt, uz ideje iz Schism Trackera, MilkyTrackera i ProTrekkr-a |
| Bubnjevi | bubnjarska mašina | Hydrogen |
| Torrent | preuzimanja | qBittorrent |
| Karting, Carstva, Kocke, Mehurići, Wesnoth | igre | SuperTuxKart, 0 A.D., Luanti, Frozen Bubble, Battle for Wesnoth (vidi [GAMES.sr.md](GAMES.sr.md)) |
| DreamCatcher | mapa uma, organizator dokumenata, pratilac toka rada | Ideje iz Minder-a, VYM-a i Heimer-a, FreeMind format, Yjs ili Automerge za uređivanje uživo (vidi [DREAMCATCHER.sr.md](DREAMCATCHER.sr.md)) |
| Kanal | YouTube i PeerTube bez reklama i naloga | FreeTube, kasnije yt-dlp i mpv (vidi [TOGETHER.sr.md](TOGETHER.sr.md)) |
| Sastanak | video pozivi, učionice | Jitsi Meet |
| Emisija | snimanje ekrana, strimovanje | OBS Studio |
| DJ pult | DJ miksovanje | Mixxx |
| Pero zajedno | jedan dokument koji piše više ljudi na lokalnoj mreži | Pero sa CRDT slojem; Collabora Online za pune kancelarijske dokumente |
| Domar | monitor sistema: zadaci, procesor, memorija, temperatura (vidi [TASKS.sr.md](TASKS.sr.md)) | Neo sopstveni, ideje iz Haiku Process Controller-a i Windows Task Manager-a |
| Mapa | mape bez interneta, rute, svaka adresa je mesto (vidi [MAP.sr.md](MAP.sr.md)) | mašina Organic Maps-a, podaci OpenStreetMap-a, libpostal |
| Instaler | stavlja NBPOS na disk, sa particijama, planom rečima i vraćanjem (vidi [INSTALLER.sr.md](INSTALLER.sr.md)) | Neo sopstveni; GPT i smanjivanje NTFS-a preko Linux kutije (ntfsresize) |
| Neo Razvodnik | šalje fajl, URL ili adresu pravom programu | plumber iz Plana 9 (vidi [PLAN9.sr.md](PLAN9.sr.md)) |
| Školsko zvono | školska avantura | Originalno, omaž igri *Skool Daze* (ZX Spectrum) |
| Spectrum kutija | emulator ZX Spectruma u Arkadi | Fuse |
| Školska klupa | zadaci za razred, rokovi, diskusija; pregled razreda i emitovanje ekrana | Neo sopstveni, ideje iz Kolibri i Moodle; Veyon za pregled razreda (vidi [EVERYDAY-APPS.sr.md](EVERYDAY-APPS.sr.md), [WRITE-SEND-TALK.sr.md](WRITE-SEND-TALK.sr.md)) |
| Razgovor | čet na lokalnoj mreži bez naloga, slike u tekstu, fajlovi prevuci-i-pusti, opcioni most ka XMPP-u ili Matrix-u (izgled inspirisan WookieChat-om, Amiga) | Avahi (mDNS), LocalSend protokol, Noise; most ka XMPP-u ili Matrix-u (vidi [WRITE-SEND-TALK.sr.md](WRITE-SEND-TALK.sr.md)) |
| Vreme | vidžet i program za prognozu, radar | Open-Meteo, nacionalne meteorološke službe |
| Kolekcija | katalog vaše muzike, filmova, knjiga, igara | SQLite, MusicBrainz; Discogs i TMDB po izboru |
| VideoCraft | konvertor videa, grupe i preseti; njegov motor stoji iza *Konvertuj u…* na svakom videu | HandBrake, FFmpeg |

Srpska imena sistemskih programa (Ormar, Pero, Abakus i tako dalje) ostaju kao u specifikaciji.
