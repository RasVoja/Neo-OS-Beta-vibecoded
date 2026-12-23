# Intelligent Crunch: sistemska i korisnička kompresija

[English](CRUNCH.md) · **Srpski** · Plan, 3. decembar 2026. Sve na ovoj strani je **[lite]**. Vlasnik je odobrio korake 508, 509 i 1054 do 1058 3. decembra 2026; kod još nije pisan.

Inspired by: V.42bis (ITU-T, modemi, 1989); Stacker (Stac Electronics, MS-DOS, 1990) i DoubleSpace (Microsoft, MS-DOS 6.0, 1993); zstd u Btrfs-u (Linux 4.14, 2017); CompactOS i `compact /exe:lzx` (Windows 10, 2015); 7-Zip BCJ2 filter (Igor Pavlov, 2001+); JPEG XL lossless JPEG transcoding (2021); Turbo Imploder i PowerPacker (Amiga, kraj 80-ih, dekranč sa trepćućim bojama); XPK biblioteke (Amiga, rane 90-e, sistemski modularni kompresori); Shrinkler (Amiga demoscena, 2014). Postojeće Neo pravilo (2026-11-04): **bez crunchovanja pojedinačnih EXE fajlova** u sistemu, jer to kvari deljenu memoriju i potpis.

Srpski aspekt: ime režima "Sabij" u srpskom UI (EN "Crunch"); Dijana pokazuje "Uštedela sam ti 3,2 GB ovog meseca"; podsećanje na Galaksiju i kasetofon, gde je svaki bajt bio bitan; uskršnje jaje `CRUNCH /GALAKSIJA` pokaže koliko bi kaseta trebalo za tvoj disk.

## Kako radi (kratko)

| Sloj | Šta | Algoritam | Ko odlučuje |
|---|---|---|---|
| Sistem (read-only slika) | kernel, programi, biblioteke | EROFS/SquashFS, LZMA2 + x86/ARM BCJ filter, ili zstd | OS, uvek |
| Rezerve (Vremeplov) | kopije, verzije | zstd -19 --long + deduplikacija | OS, uvek |
| Instalacije (neopak) | paketi programa | xz + BCJ, potpisano posle kompresije | OS, uvek |
| Podaci programa | ENV:, logovi, keš, baze | zstd nivo 1-3 (LZ4 za vruće) | OS, po potrebi (probna kompresija) |
| Korisnički fajlovi | dokumenti, WAV, BMP, CSV... | zstd, nivo po izboru | **korisnik** ("Crunchuj"), samo gde ima smisla |
| Izlaz napolje | USB, mreža, mejl | raspakovano | korisnik može izabrati "pošalji crunchovano" |

OS kompresuje sve što sam piše (sistem, rezerve, instalacije, podatke programa). Pre kompresije uzme probu od 64 KB: ako dobitak bude ispod 5%, fajl se označi kao nekompresibilan i više se ne dira. Korisnik dobija "Crunchuj" za svoje fajlove, ali samo po ekstenzijama gde to ima smisla. Sve što ide napolje (USB, mreža) ide raspakovano, osim kad korisnik izabere drugačije.

## Arhitektura: crunch.library (omaž Amiga XPK)

| Deo | Amiga uzor | Neo rešenje |
|---|---|---|
| Glavna biblioteka | xpkmaster.library | `crunch.library` (Rust servis, isti API za sve programe) |
| Podbiblioteke sa 4 slova | xpkNUKE, xpkSQSH, xpkIMPL... | `ZSTD`, `LZ4F`, `LZMX` (LZMA2+BCJ x86/ARM), `FLAC`, `JXLT` (JPEG XL lossless), `BROT` (Brotli za web), `SHRK` (Shrinkler, samo za prenos) |
| Izbor po tipu fajla | (ručno) | `ENV:crunch/tipovi`: tekst i logovi → ZSTD, EXE/ELF → LZMX, WAV → FLAC, JPG → JXLT (samo ručno), vruće → LZ4F, već kompresovano → ništa |
| Režim 0-100 | XPK "mode" (brzina prema sabijanju) | isti broj 0-100, preslikan na nivo algoritma |
| Prepoznavanje starih formata | XFD (xfdmaster.library) | `uncrunch` čita Imploder, PowerPacker, XPK, Shrinkler, ZIP, GZ, 7Z, ZST (samo raspakivanje) |
| Transparentno na disku | XFH handler | Neo FS sloj koristi istu biblioteku (korak 508) |
| Podešavanja | XPK prefs | `ENV:crunch` + panel u Podešavanjima i Fajl > Crunchuj |
| Bezbednost | (nije postojala) | podbiblioteke potpisane, dekoderi memorijski sigurni (Rust), izolovan servis |

Programi ne moraju sami da znaju kompresiju: pozovu `crunch.library` i dobiju sve metode, kao na Amigi, gde je svaki program koji podržava XPK odmah dobijao i svaki novi kompresor. Nova metoda je samo nova potpisana podbiblioteka. Isti kod koristi fajl sistem za transparentnu kompresiju, Vremeplov za rezerve i korisnik za ručno "Crunchuj". Za stare Amiga fajlove `uncrunch` radi kao XFD, pa se disketa sa Imploder programima otvara direktno.

## Ekstenzije

| Crunchuje se (ima smisla) | Ne crunchuje se (već kompresovano) |
|---|---|
| TXT, LOG, CSV, JSON, XML, SVG, HTML, MD | JPG, PNG, GIF, WEBP, AVIF, HEIC |
| BMP, TIFF (nekompresovan), PSD, RAW (deo) | MP3, AAC, OGG, OPUS, FLAC |
| WAV, AIFF | MP4, MKV, MOV, WEBM |
| EXE, DLL, ELF, SO (samo u FS sloju, ne UPX) | ZIP, 7Z, RAR, GZ, XZ, ZST |
| ISO, IMG, VHD, baze (SQLite) | DOCX, XLSX, PPTX, ODT, EPUB, JAR, APK (ZIP iznutra) |

Levo su tipovi koji se dobro sabijaju (tekst, sirove slike i zvuk, izvršni fajlovi i slike diskova). Desno su tipovi koji su već kompresovani, uključujući Office i ODF dokumente koji su ZIP iznutra; za njih "Crunchuj" nije ponuđen.

## Koraci 508, 509 i 1054 do 1058 (odobreno 3. decembra 2026)

| Korak | Šta | Procena |
|---|---|---|
| 508 | `crunch.library` + podbiblioteke ZSTD/LZ4F/LZMX, režim 0-100, i sloj u Neo FS (kao XFH): transparentna kompresija po bloku, probna kompresija i oznaka "nekompresibilno" | ~2,5 č-m |
| 509 | Klase podataka: sistem (LZMA2+BCJ ili zstd), Vremeplov (zstd --long + dedup), neopak (xz+BCJ), podaci programa (zstd 1-3) | ~1,5 č-m |
| 1054 | Korisnički "Crunchuj / Odcrunchuj": desni klik, ikona u traci, stavka u pull-down meniju (Fajl > Crunchuj), Info prozor pokazuje uštedu, lista ekstenzija u ENV: | ~1,5 č-m |
| 1055 | Izlaz napolje raspakovano: kopiranje na USB, mrežu i mejl raspakuje; opcija "Pošalji crunchovano (.zst / .7z)" | ~1 č-m |
| 1056 | EXE/ELF politika: BCJ filter u FS sloju za sistem i neopak; za prenos jednog programa ručno `SHRK` (Shrinkler) ili UPX, isključeno, uz upozorenje | ~1 č-m |
| 1057 | Neo DOS: `CRUNCH` (METHOD=ZSTD MODE=80), `UNCRUNCH` (XFD-style), `CRUNCH INFO`; Dijana mesečni izveštaj; docs SR+EN, testovi, plan demo HTML i videa | ~1 č-m |
| 1057a | Retro "Imploder" dodir (opciono): dok Crunch radi, ivica ekrana treperi bojama kao Amiga dekranč; isključeno podrazumevano | u 1057 |
| 1058 | Pametno za već kompresovano (opciono, samo korisnik): JPG kroz JPEG XL lossless (~20% manje, bit-tačan povratak), WAV u FLAC; izvoz vraća original | ~1,5 č-m |

Ukupno oko 10 čovek-meseci (procena). Svaki korak poštuje pravilo nove funkcije: ikona ili start meni plus stavka u pull-down meniju, docs SR+EN, "Inspired by", plan demoa.

## Odgovor: postoji li za EXE nešto bolje od ZIP maksimuma?

Izmereno u cloud kontejneru 2026-12-03 na pet Linux x86-64 programa (git, python3.12, zstd, xz, bash; ukupno 14,7 MB), jedna nit. Brzine raspakivanja uključuju pokretanje programa pa su niže od stvarnih.

| Kompresor | Veličina od originala | Prema ZIP max | Raspakivanje | U fajl sistem? |
|---|---|---|---|---|
| ZIP -9 (Deflate) | 41,2% | osnova | ~130 MB/s | ne (NTFS LZNT1 je sličan) |
| LZ4 -9 | 48,2% | +17% veće | ~880 MB/s | da (EROFS, ZFS) |
| zstd -19 --long | 34,7% | **-16%** | ~400 MB/s (realno 1+ GB/s) | **da** (Btrfs, ZFS, EROFS, SquashFS) |
| xz -9e (LZMA2) | 32,4% | -21% | ~58 MB/s | da, samo read-only (SquashFS, EROFS) |
| xz + x86 BCJ filter | 30,3% | **-26%** | ~59 MB/s | **da, read-only** (SquashFS xz+BCJ, EROFS) |
| 7-Zip -mx9 | 32,3% | -22% | ~49 MB/s | ne (arhiva) |
| UPX --best --lzma (samo python3.12) | 25,6% | -27% (prema ZIP istog fajla; xz+BCJ na istom fajlu 24,9%) | brzo, ali pri svakom pokretanju | ne, menja sam EXE |
| kkrunchy / Crinkler (demoscena) | najbolje za 4-64 KB | nemereno | sporo pakovanje | ne, samo Windows, antivirus lažne uzbune |
| PAQ8 / ZPAQ / cmix | ~-40-50% | nemereno | ~1 MB/s ili sporije | ne, prespor |

Da, postoji. Za izvršne fajlove stvarni dobitak daje **LZMA2 sa BCJ filterom** (7-Zip, xz `--x86`, `--arm64`): filter pretvara relativne adrese skokova u apsolutne pa se ponavljaju, i ovde je bio 26% manji od ZIP maksimuma. To ide u fajl sistem, ali samo za read-only sloj (SquashFS, EROFS), što je tačno naš sistemski sloj. Za fajlove koji se menjaju najbolji izbor je **zstd** (16% bolje od ZIP-a, a raspakuje 3-8 puta brže), jer ga Btrfs i ZFS već koriste. **UPX** daje sličnu uštedu (na istom fajlu xz+BCJ je čak bio malo bolji), ali ga ne preporučujem za sistem: EXE se raspakuje u RAM pri svakom pokretanju, gubi se deljena memorija između procesa, kvari potpis i antivirusi ga često prijavljuju. Zato ostaje samo kao ručna opcija "za prenos" (korak 1056). PAQ/cmix sabijaju najviše, ali su prespori za bilo šta osim arhiva.
