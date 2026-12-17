# Kako da popravimo slabosti programa koje isporučujemo

[English](APP-GAPS.md) · **Srpski** · Dodato 16. decembra 2026.

Vlasnik je pitao (16. decembra 2026) kako da unapredimo nedostatke programa koje isporučujemo, uz tabelu poređenja GIMP-a, Inkscape-a i Kdenlive-a sa Adobe Photoshop-om, Illustrator-om, Premiere Pro-om i DaVinci Resolve-om. Vlasnik je 17. decembra 2026. rekao **„Da“**: koraci iz odeljka 5 (**841 do 851**) upisani su u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Samo docs, još ništa nije kodirano.

Pravila projekta važe i ovde: **funkcije idu u postojeće programe** (NeoPhoto, NeoFilm, Album, Quill), ne pravimo nove aplikacije; svaka ideja ima *Inspired by*; svaka AI pomoć je **lokalna, offline i isključena dok je ne uključiš**, bez AI iz oblaka kompanije; ispravke šaljemo nazad autorima (upstream, koraci 787 i 788).

## 1. Šta isporučujemo i gde smo danas

| Neo ime | Zasnovano na | Najnovija verzija (provereno 16. 12. 2026) | Već planirano kod nas |
| --- | --- | --- | --- |
| **NeoPhoto** (fotografija) | GIMP | 3.2 (mart 2026): nedestruktivni slojevi, vektorski i povezani slojevi, RAW preko ART-a | 723 do 727 izgled u 1.0, 728 nativni izgled u 1.1, 732 najsvežiji paketi |
| **NeoPhoto** (crtanje i dizajn) | Inkscape | 1.4.x; 1.5 je u alfi (GTK4, kartice, novi PDF izvoz CapyPDF) | isto |
| **NeoFilm** | Kdenlive | 25.12; 26.04 i plan za 10/12-bitnu boju, OpenFX, dopesheet | 286 do 291 (kodeci, hardversko kodiranje, proksiji, *Pretvori u…*) |
| **Album** | gThumb | — | 723 do 727 |

## 2. Slabosti iz tabele i kako ih zatvaramo

Četiri vrste odgovora: **(A)** isporučimo i podesimo ono što već postoji kao slobodan softver, unutar istog Neo programa; **(B)** dodamo Neo uslugu koju dele svi programi; **(C)** pošaljemo ispravku autorima; **(D)** iskreno kažemo gde ne stižemo.

### 2.1 NeoPhoto naspram Photoshop-a

| Slabost | Odgovor | Vrsta | Inspired by |
| --- | --- | --- | --- |
| **AI alati** (Generative Fill, Content-Aware Fill) | Prvo **bez AI**: *Pametno popravi* (Heal Selection iz Resynthesizer-a, G'MIC inpaint) u meniju Filteri. Zatim **lokalni AI** kroz Neo Neural API (846 ispod): uklanjanje predmeta (LaMa), uklanjanje pozadine, uvećanje slike; model na disku, ništa ne ide na mrežu. Pravi *generativni* fill tek u 1.2, isključen, posle provere licence modela | A + B | Resynthesizer (Paul Harrison, 2000); Content-Aware Fill (Adobe, Photoshop CS5, 2010); LaMa (Samsung AI, 2021) |
| **RAW fotografije** | GIMP 3.2 već otvara RAW kroz darktable, RawTherapee ili ART. Mi isporučujemo **darktable** kao *Razvij RAW* sobu u NeoPhoto-u, bira se sama; Album pokazuje RAW sličice (LibRaw) | A | Lightroom (Adobe, 2007); darktable (2009) |
| **Pun CMYK tok za štampu** | GIMP 3.x ima CMYK birač, meko probno prikazivanje i ukupnu pokrivenost bojom; nedostaje izvoz spreman za štampariju. Jedna Neo usluga `neo-print.library` (CapyPDF + LittleCMS): **PDF/X-4 i CMYK TIFF** iz NeoPhoto-a, Quill-a i Albuma, sa profilima koje štamparije traže | B + C | PDF/X (ISO 15930, 2001); Scribus izvoz za štampu (2003); CapyPDF (Jussi Pakkanen, 2022) |
| **Brzina na velikim fajlovima** | Neo profil (deo 727) podešava keš pločica i broj niti po RAM-u i jezgrima (na WRX80 sa 64 GB keš može biti veliki), swap na NVMe; meri se sa `BENCH` (662). **(D)** Za ogromne PSD fajlove Photoshop ostaje brži | A + D | GEGL (GIMP, 2000-te); Photoshop scratch disk (1990) |

### 2.2 NeoPhoto (dizajn) naspram Illustrator-a

| Slabost | Odgovor | Vrsta | Inspired by |
| --- | --- | --- | --- |
| **Napredna OpenType tipografija** | Inkscape ima karticu OpenType svojstava i promenljive fontove; mi dodajemo Neo pregled fontova sa svojstvima (ligature, mala kapitala, brojevi) i, posebno, **ispravnu srpsku ćirilicu**: kurzivni oblici б, г, д, п, т (OpenType `locl` za srpski) rade samo ako je jezik teksta `sr`. Neo to postavlja sam u Inkscape-u, GIMP-u, Quill-u i naslovima u NeoFilm-u, a ispravke šaljemo autorima | B + C | OpenType `locl` (Microsoft i Adobe, 1996 do 2000); Font Book (Apple, 2003) |
| **Gotove postavke za štampu (CMYK/PDF)** | Ista `neo-print.library`; postavke *Štamparija (PDF/X-4)*, *Kućni štampač*, *Veb*; Inkscape 1.5 već prelazi na CapyPDF, pa ide uz njihov pravac | B + C | Adobe PDF postavke (Acrobat, 1990-te) |
| **Brzina velikog platna** | Neo profil: niti za crtanje, keš, prekidač *Brzi pregled* (obrisi bez filtera) na Traci programa; 1.5 donosi GTK4. **(D)** Na hiljadama objekata Illustrator je još brži | A + D | Outline mode (Illustrator, 1987) |
| **Creative Cloud veze** | Bez oblaka: **zajedničke biblioteke** boja, simbola, četki i fontova u `WORK:Biblioteke/`, iste u NeoPhoto-u, NeoFilm-u i Quill-u; između tvojih računara preko Syncthing-a (bez naloga) | B | CC Libraries (Adobe, 2014); Syncthing (2013) |

### 2.3 NeoFilm naspram Premiere Pro-a i DaVinci Resolve-a

| Slabost | Odgovor | Vrsta | Inspired by |
| --- | --- | --- | --- |
| **GPU efekti i renderovanje** | Hardversko kodiranje i dekodiranje već planiramo (287), proksiji (288) čuvaju glatkoću. GPU efekte uključujemo tek kad MLT/OpenFX put bude stabilan; do tada efekti na procesoru, ali na svim jezgrima (658). **(D)** Resolve je na GPU-u daleko ispred | A + D | Mercury Playback Engine (Adobe, 2010) |
| **Dubinsko podešavanje boje** | Radni prostor *Boja* u NeoFilm-u: vektorskop, talasni oblik i histogram jedan pored drugog, krivulje, 3D LUT, paket otvorenih LUT-ova; 10/12-bitna boja čim stigne u Kdenlive (njihov plan za 2026) | A + C | DaVinci Resolve color page (Blackmagic, 2004 kao zasebni sistem) |
| **Stabilnost** | Kod nas Kdenlive ne radi na Windows-u, nego u Linux kutiji, gde je najstabilniji. Dodajemo: automatsko snimanje projekta, snimak projekta u Vremeplovu pre izvoza, Grim Reaper gasi samo pali program, izveštaj o padu ide autorima samo ako ti to izabereš | A + B | Guru Meditation (Amiga, 1985); Premiere auto-save (Adobe) |
| **Pokretna grafika** | **Glaxnimate** (KDE, za animirane klipove, Kdenlive ga već poziva) isporučujemo u NeoFilm-u; šabloni naslova na srpskom, latinica i ćirilica; Natron za kompoziciju kao opcioni pro paket | A | After Effects (1993); Glaxnimate (2020) |

### 2.4 Slabosti koje nisu u tabeli, a korisnik ih oseti prvog dana

| Slabost | Odgovor | Inspired by |
| --- | --- | --- |
| **Navike iz Adobe-a** | *Prečice kao u Photoshop-u / Illustrator-u / Premiere-u* (jedan prekidač), rečnik imena menija (*Layer Mask = Maska sloja*), strane *Ako dolaziš iz Adobe-a* u COMING-FROM | Keymaps u Kdenlive-u i Blender-u; Help Viewer (Apple) |
| **Fajlovi drugih programa** | PSD (slojevi) u NeoPhoto-u, AI/PDF u Inkscape-u, montaže iz Premiere-a i Resolve-a kroz OpenTimelineIO, FCPXML ili XML gde ih Kdenlive čita (**proveriti** koji formati rade u 25.12) | OpenTimelineIO (Pixar, 2017) |
| **Tri prozora umesto jednog programa** | Već planirano: Neo okvir, meniji gore, Neo birač fajlova (723 do 727); ovde samo zajednička lista skorašnjih fajlova i *Otvori u…* između njih | — |

## 3. Srpski ugao

| Ideja | Zašto je srpska |
| --- | --- |
| Ispravni kurzivni oblici srpske ćirilice svuda (OpenType `locl`) | Ruski kurziv je podrazumevan u većini fontova; srpski čitalac to odmah vidi. Prvi test liste za svaki font i svaki program |
| Postavke za štamparije u Srbiji | Uobičajeni profil ISO Coated v2 (FOGRA39) i PDF/X-4, ćirilični fontovi uvek ugrađeni; **proveriti** sa dve štamparije |
| Šabloni naslova u NeoFilm-u | *Vesti*, *Svadba*, *Slava*, *Školska priredba*, ćirilica i latinica |
| Otvoreni LUT paket *Beograd '85* | Topli tonovi starog filma, kao omaž jugoslovenskom filmu osamdesetih |

## 4. Šta iskreno ne obećavamo

- Da će NeoPhoto ili NeoFilm biti **isti** kao Photoshop, Illustrator, Premiere ili Resolve. Cilj je: sve što kućni korisnik, škola i mali studio rade, bez pretplate i bez oblaka.
- Generativni AI u 1.0. On dolazi najranije u 1.2, isključen, sa otvorenim modelom čiju licencu proverimo.
- Rokove koje ne držimo mi: 10-bitna boja u Kdenlive-u i color-managed PDF u Inkscape-u zavise od autora tih programa; mi pomažemo, testiramo i šaljemo ispravke.

## 5. Koraci 841 do 851 (u roadmapu od 17. decembra 2026)

Brojevi 832 do 840 su predlog za napredni hardver ([FUTURE-READY.sr.md](FUTURE-READY.sr.md)), pa ovaj kreće od **841**. Svaka stavka ima mesto u meniju programa i u pull-down meniju.

| Korak | Šta | Verzija | Procena | Inspired by |
| --- | --- | --- | --- | --- |
| 841 | *Pametno popravi* bez AI u NeoPhoto-u (Resynthesizer, G'MIC), Filteri › Pametno popravi | 1.0, uz 727 | 0,6 č-m | Resynthesizer (2000); Content-Aware Fill (2010) |
| 842 | *Razvij RAW*: darktable kao RAW soba NeoPhoto-a, RAW sličice u Albumu (LibRaw), Datoteka › Razvij RAW | 1.1 | 1,2 č-m | Lightroom (2007); darktable (2009) |
| 843 | `neo-print.library` (CapyPDF + LittleCMS): PDF/X-4 i CMYK TIFF iz NeoPhoto-a, Quill-a i Albuma, postavke za štamparije, Datoteka › Pripremi za štampu; Neo DOS `PRINTREADY` | 1.1 | 3 č-m | PDF/X (2001); Scribus (2003) |
| 844 | Tipografija: pregled OpenType svojstava, jezik teksta `sr` sam po sebi, ispravan srpski kurziv u svim programima, ispravke autorima | 1.1 | 1,5 č-m | OpenType (1996); Font Book (2003) |
| 845 | Neo profili brzine za GIMP, Inkscape i Kdenlive po RAM-u, jezgrima i GPU klasi, mereno sa `BENCH`; *Brzi pregled* za veliko platno | 1.0, uz 727 | 0,8 č-m | Photoshop Performance prefs (Adobe) |
| 846 | Lokalni AI u NeoPhoto-u i NeoFilm-u: uklanjanje predmeta i pozadine, uvećanje, titlovi iz govora (Whisper, Kdenlive ga već ima); sve isključeno dok ne uključiš; generativni fill u 1.2 | 1.1 (+1.2) | 3 č-m | Core ML (2017); LaMa (2021) |
| 847 | Radni prostor *Boja* u NeoFilm-u: skope, krivulje, 3D LUT, otvoreni LUT paket i *Beograd '85*; 10-bit kad stigne | 1.1 | 1,5 č-m | DaVinci Resolve (2004) |
| 848 | Pokretna grafika: Glaxnimate u NeoFilm-u, srpski šabloni naslova; Natron kao opcioni pro paket | 1.1 | 1,5 č-m | After Effects (1993) |
| 849 | Zajedničke biblioteke boja, simbola, četki i fontova (`WORK:Biblioteke/`), Syncthing između tvojih računara | 1.1 | 1,5 č-m | CC Libraries (2014) |
| 850 | *Dolaziš iz Adobe-a*: prečice, rečnik menija, uvoz PSD, AI/PDF i montaža (OpenTimelineIO); strane u COMING-FROM | 1.1 | 1,5 č-m | OpenTimelineIO (2017) |
| 851 | Tabela slabosti po izdanju: posle svakog novog GIMP-a, Inkscape-a i Kdenlive-a (732) ova strana se osveži, ispravke idu autorima (787, 788) | 1.1, trajno | 1 č-m | — |
| | **Ukupno** | | **oko 17 č-m** (1.0: 1,4; 1.1: oko 15,5; deo 846 u 1.2) | |

## 6. Odluke (donete uz „Da“, 17. decembra 2026, kako je predloženo)

| # | Pitanje | Predlog |
| --- | --- | --- |
| D1 | Koraci 841 do 851 u roadmap? | Da; 841 i 845 u 1.0 uz 727, ostalo 1.1 |
| D2 | darktable kao RAW soba (veliki program, ali najbolji otvoreni) ili lakši ART/RawTherapee? | darktable, uz ART kao rezervu |
| D3 | Natron i Blender kao opcioni pro paketi u NeoFilm-u? | Natron da, Blender kasnije (velik) |
| D4 | Srpske štamparije: da li imaš jednu ili dve kojima bismo poslali probni PDF/X? | Ako da, javi ime, poslaćemo samo kad ti kažeš |

## Izvori

[GIMP 3.2 beleške o izdanju](https://www.gimp.org/release-notes/gimp-3.2.html) · [Inkscape 1.5 beleške (u razvoju)](https://wiki.inkscape.org/wiki/Release_notes/1.5) · [Inkscape plan upravljanja bojom](https://wiki.inkscape.org/wiki/Color_Management_Planning) · [Stanje Kdenlive-a 2026](https://planet.kde.org/kdenlive-2026-04-18-state-of-kdenlive-2026/) · [Kdenlive 25.12](https://kdenlive.org/news/releases/25.12.0)
