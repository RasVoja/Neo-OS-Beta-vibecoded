# Put do 1.0: svi koraci po redu važnosti

[English](ROADMAP-1.0.md) · **Srpski** · Plan, 29. novembar 2026.

Vlasnik je tražio (29. novembra 2026): *„Prioritizuj i primeni sve navedene inspiracije OS-a u roadmapu.”* Od 18. novembra 2026. na mnogo strana isplanirano je više od 230 koraka kodiranja (138 do 443), svaki iz jedne inspiracije. Ova strana ih stavlja u **jedan redosled rada** za Neo Boing Platinum OS Lite 1.0, sa procenom u čovek-mesecima (č-m) i stanjem za svaku grupu. Spiskovi koraka na drugim stranama ostaju kakvi jesu; ova strana samo kaže **šta ide prvo**.

Sve u grupama 1 do 5 je **[lite]**: softver za obične x86_64 i ARM računare, bez Neo hardvera. Grupa 6 je odvojena.

## Gde smo

```
Urađeni koraci kodiranja:  138 od 443 planiranih   [##################----------------------------------]  36 %
Urađen posao:              oko 45,1 č-m od procene od 5 350 č-m za 1.0   [#---------]  0,84 %
```

Korak 138 (Restart) je gotov (PR #121); koraci 139 do 147 slede u istoj seriji. Po želji vlasnika **ICE Look ide napred**: koraci 148 i 149 (jednostavan izbor izgleda, pa ICE Look kao prvi izgled u njemu) dolaze odmah posle te serije, mnogo pre uređivača tema.

## Redosled rada

Pravilo za redosled: **prvo ono što smeta testiranju na vlasnikovom računaru** (AMD Threadripper PRO 3945WX, ASUS WRX80, 64 GB, Intel Arc B580, 1920 x 1080), **zatim ono što traži prvi ISO sa stolom, Dijanom i osnovnim programima**, zatim čuvanje podataka i pomoć, zatim izgledi, pa napredne i moderne ideje. Korak iz kasnije grupe može ranije kad je mali i kad ga nešto iz ranije grupe traži.

| # | Grupa | Koraci | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 1 | Testiranje na Threadripper-u i Arc B580, i rani ICE Look | 138 do 149, 438, 442, 298 do 303, 331, 333 do 336, 339 do 344 | 83,3 č-m | 138 gotov, ostalo planirano |
| 2 | ISO prekretnica: sto, Dijana, osnovni programi, tutorijal pri prvom paljenju | 150 do 159, 168 do 173, 194 do 197, 206 do 209, 222 do 232, 366 do 369, 372 do 374, 443 | 64,7 č-m | sto, Dijana na Traci i njena Kanta su gotovi (koraci 1 do 137); ostalo planirano |
| 3 | Čuvanje podataka: bekap, podešavanja, Obnova, pomoć uvek sveža | 277 do 280, 361 do 365 | 20 č-m | `ENV:` i `ENVARC:` u Neo DOS-u gotovi (koraci 134 do 136); ostalo planirano |
| 4 | Teme i skinovi (sada mali preview; demoi i videi na prekretnicama) | 267, 285, 304 do 309, 312, 316 do 324, 328, 370 do 371, 376 do 381, 439 do 441 | 23 č-m | planirano |
| 5 | Napredne ideje i moderne inspiracije | ostali [lite] koraci, spisak ispod | 372 č-m | planirano |
| 6 | Nije za 1.0 ili je konceptni hardver, odvojeno | nema | ne broji se | samo ideje |
| | **Grupe 1 do 5** | | **oko 563 č-m** | |

Koraci dodati posle 30. novembra 2026 (na primer Roots 382 do 388, Osternostalgie, Neo Zen 390 do 396, Grim Reaper 490 do 494, CPU profili 495 do 503 u [CPU-PROFILES.sr.md](CPU-PROFILES.sr.md), Prva pomoć 504 do 507 u [RECOVERY.sr.md](RECOVERY.sr.md), brži boot i ekran pri paljenju 444 do 447) svrstani su u grupe po istom pravilu i opisani u [PROGRESS.md](PROGRESS.md); ovde nisu ponovo nabrojani. Brojevi 438 do 443 su ranije bili 382 do 387 i promenjeni su da se ne sudaraju sa Roots-om.

Ovo su procene, ne izmeren rad. To su samo planirani koraci; procena od 5 350 č-m za 1.0 sadrži i osnovni sistem (prelazak na Genode na seL4, drajvere, Linux kutiju, prevode, testove). Koraci 355 do 443 još nisu dodati u 5 350 č-m.

### Grupa 1: šta smeta testiranju na vlasnikovom računaru

Vlasnik svaki ISO testira na Threadripper-u sa Arc B580. Sve što otežava testiranje (nema restarta bez dugmeta za struju, prozori ne mogu da se razvuku, ne može da se sačuva ono što je na ekranu, nema zvuka, pogrešna veličina ekrana, disk na koji ne može da se piše) ide prvo.

| Koraci | Šta | Inspirisano (platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 138 | **Restart** u Neo meniju i **Ctrl+Neo+Neo** (Ctrl+Amiga+Amiga) | Amiga reset Ctrl+Amiga+Amiga (Commodore, 1985) | 0,5 č-m | gotovo (PR #121) |
| 139 | **Promena veličine** povlačenjem ivice prozora, dupli klik na naslov za uvećanje | Mac OS kutija za uvećanje (Apple, 1987); ivice u Windows-u 95 (1995) | 0,5 č-m | urađeno (2. decembar 2026) |
| 140 | **`GRAB:`**, snimač ekrana, čuva u `TEMP:` i na FAT32 ili NTFS stikove | Amiga programi za snimanje ekrana (1980-te, treba proveriti) | 0,5 č-m | urađeno kao koraci 520 do 525 (`GRAB`, `RECORD`; FAT32 i NTFS stikovi su korak 526) |
| 141 | **`TEMP:` se sam čisti** pri startu i kad ponestane mesta | AmigaOS `T:` u `RAM:` (1985) | 0,3 č-m | urađeno kao koraci 523 do 525 (`TEMP:`, `TEMPHOURS`) |
| 142 | **Tutorijal** pri prvom paljenju iz menija Pomoć (prvi deo koraka 366) | Mac OS Guided Tour (Apple, 1980-te), AmigaGuide (1992) | 0,5 č-m | urađeno (3. decembar 2026): pet strana, Pomoć, Neo meni, `TOUR` |
| 143 | **Pokazivač** beli sa crnom ivicom (prvi deo koraka 370 i 371) | Amiga Workbench uređivač pokazivača (1985) | 0,3 č-m | urađeno (3. decembar 2026) |
| 144 | Ekran **Guru Meditation**: pad kaže šta se desilo, sa kodom i mirnim putem nazad | Amiga Guru Meditation (Commodore, 1985); RISC OS prozori sa greškom (Acorn, 1987) | 0,5 č-m | prvi deo gotov (2. decembar 2026), prozor na stolu su koraci 490 do 494 |
| 145 | Grey Office (NT 4.0 i 2000) i Clear Grey (MATE) kao mali preview (deo koraka 316 i 319, grupa 4) | Windows NT 4.0 (1996), MATE (2011) | 0,5 č-m | urađeno (3. decembar 2026): boje, 3D ivice, teget naslov; `SETENV look office` i `mate` |
| 146 | **Zvuk**: HDA → ALSA → PipeWire, prvi deo Sonic Weapon-a | Amiga AHI (1996), ALSA (1998), PipeWire (2017) | 1,5 č-m | prvi deo urađen (3. decembar 2026): HD Audio, put do izlaza nađen sam, `SOUND`, `SOUND TEST`; ALSA i PipeWire kasnije |
| 147 | Vidžet oblik programa (prvi deo koraka 325, grupa 5) | BeOS Replicants (1998) | 0,5 č-m | planirano |
| **148** | **Izbor izgleda** (jednostavan, potpuno izborni, privremeni): pri startu, pre stola, mali spisak *Neo Srebro* ili *ICE Look*; izbor se čuva u `ENVARC:look`; novi izbor važi posle restarta (korak 138) ili *Ponovo pokreni sto*, kao što Linux ekran za prijavu bira radno okruženje za sledeću sesiju | Linux menadžeri prijave (GDM, LightDM meni sesije, 2000-te); Amiga Early Startup Control (Kickstart 2.0, 1990) | 0,5 č-m | **gotovo** (3. decembar 2026): Neo DOS `LOOKMENU` (i `LOOKS`, `IZGLED`), na startu kad je `ENVARC:lookmenu` uključen, Neo meni › Izgled pri startu; izgled važi odmah, `ENVARC:look` ga čuva |
| **149** | **ICE Look, rano izdanje**, prvi izgled koji izbor nudi: boje papira, mastila, trake i okvira (Q1), palete ICE 4 i ICE 8 (Q2), četvrtasti prozori sa okvirom u boji (Q4), gedžeti Pomeri, Veličina, Uspavaj i Esc u QL stilu (Q5) i stavka **RESET** (Q12, ispod). Fiksne boje stola postaju mali zapis palete, prvi komad jedinstvenog fajla teme iz koraka 224 | QL ICE (Eidersoft, 1985); QJump Pointer Environment (1986); Sinclair QL dugme za reset (1984) | 1 č-m | **gotovo** osim Neo QL fonta (korak 267): paleta, ICE boje, ICE 8 (Q2), QL gedžeti Move, Esc, Sleep, Resize (Q5), RESET kvadrat i pitanje na Traci (Q12), 3. decembar 2026 |
| **438** | **Facelifting u letu**: promeniš izgled sa Trake; sto sačuva svaki otvoren prozor, sam se odjavi i ponovo prijavi za nekoliko sekundi i vrati te tamo gde si stao, u novom izgledu. Radi za svaku kodiranu temu. Korak 148 ostaje izbor pri startu | Vraćanje sesije u GNOME-u i KDE-u (2000-te); Mac OS X Lion Resume (Apple, 2011); meni sesije na Linux ekranu za prijavu (2000-te) | 1,5 č-m | planirano |
| **442** | **`AVAIL` na Amiga način**: kao AmigaDOS `AVAIL` sa kolonama CHIP i FAST, pokazuje **VRAM** (memorija grafičke kartice, današnji CHIP), **RAM** (sistemska memorija, FAST) i **DISK**, sa izbornim redom za šalu (`AVAIL FUN`: *„CHIP-a ima napretek, Guru i dalje spava”*); `MEM` zadržava GB i procente | AmigaDOS `AVAIL` (Commodore, 1985) | 0,3 č-m | **gotovo** (3. decembar 2026): VRAM sa PCI magistrale dok ne dođe Neo RTG; `AVAIL VRAM`, `AVAIL FUN` |
| bez broja | Popravke iz svakog novog Threadripper izveštaja (uvek prve, u sledećoj rundi) i niti na svakom procesoru | AmigaOS Exec (1985) | 1 č-m | planirano |
| 331 | Jezgro Sonic Weapon-a: sam nalazi najbolji režim, profili Svakodnevni i Studio | AHI (1996), PipeWire (2017) | 3,5 č-m | planirano |
| 333 do 336 | **Neo RTG**: jedan zapis mogućnosti, lak nativni drajver za ekran (prvo Intel Xe, za Arc B580), rezervni režimi 800 x 600, 1024 x 768, 1920 x 1080, najveće osvežavanje | CyberGraphX (Amiga, 1995), Picasso96 (Amiga, 1996) | 20 č-m | planirano |
| 339 do 344 | **Sopstveni fajl sistem** i handleri: FAT32, exFAT, NTFS i ext4 za čitanje i pisanje, sistemski volumen samo za čitanje | Amiga FFS (1988), PFS3 (1990-te), SFS (1998), ZFS (2005), btrfs (2009) | 34 č-m | planirano |
| 298 do 303 | NVMe sa redom po jezgru, DMA kroz IOMMU, Resizable BAR do Arc-a | Plan 9 (1992), BeOS (1995), io_uring (Linux, 2019) | 14 č-m | planirano |

### Grupa 2: ISO prekretnica

ISO za prekretnicu ima sto (GUI), Dijanu koja na njemu živi i nekoliko osnovnih programa, i novog korisnika dočekuje tutorijalom. Sto sa prozorima, ekranima, Trakom, Dijaninim savetima i njenom Kantom je gotov (koraci 1 do 137).

| Koraci | Šta | Inspirisano (platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 222 do 228 | Neo Kit gedžeti, jedan fajl teme, Neo ikone, sličice, jedan server obaveštenja, spuštanje u ikonu | MUI (Amiga, 1993), MagicWB (1993), Enhancer (2000-te) | 11 č-m | planirano |
| 366 do 369 | Pomoć za ceo sistem (Uradi, Nauči, Pogledaj, Otvori), tutorijal pri prvom paljenju, *Ako dolaziš sa…* | AmigaGuide (1992), Mac OS Balloon Help (1991) | 10 č-m | planirano |
| 372 do 374 | Jezik pored sata, engleski ili srpska latinica pri prvom paljenju, dvojezični Neo DOS | Amiga Locale (1992) | 5 č-m | 374 urađen (ćirilični raspored, UTF-8 u Neo DOS-u); 372 urađen (radna površina SR · EN, EN, SR ili СР, klik na sat); 373 urađen (Neo DOS na srpskom, latinicom ili ćirilicom) |
| 590 do 597 | **Ćirilični izgled *Ја волим Србију*** (vlasnik, 3. decembar 2026: odmah posle ćirilice, PR #162) | srpski ćirilični bukvari i natpisi (proveriti u PR #162) | vidi PR #162 | prvi deo urađen (4. decembar 2026): izgled (broj 6, `SETENV look srbija`), sve na ćirilici dok je uključen, paleta i tkani rub, odziv `Бре>` i ćirilične naredbe, `RECNIK` sa osam reči, `BRE`; zatim 592 i 593: tri pozadine, *Gozba*, Dijanina marama i Čika Bre na Traci; 594: traka sa ražnjem i ekran pri pokretanju sa svojim redovima; 596: `RECNIK DODAJ`, `LISTA` i reč dana; 597 prvi deo: Pomoć › Rečnik u traci menija; 595: frula, kucanje i truba, čuvar ekrana Kolo; prozor rečnika i skinovi programa dolaze kasnije |
| 150 do 159 | Pristupačnost: visok kontrast, samo tastatura, Orca preko AT-SPI2, razmera 100 do 300 posto, smanjeno kretanje | WCAG 2.0 (2008), GNOME AT-SPI (2000-te) | 8 č-m (procena ove strane) | planirano |
| 206 do 209 | Zadaci, Domar i temperatura pored sata | AmigaOS Exec (1985), BeOS Deskbar (1996), RISC OS iconbar (1987) | 4 č-m | planirano |
| 229 do 232 | Instalater sa planom rečima i poništavanjem, ponuda drajvera i firmvera | Haiku Installer (2000-te), fwupd (2015) | 10 č-m | planirano |
| 168 do 173 | Prvi svakodnevni programi preko Flatpak-a, sa pravilima Brave | Flatpak (2015) | 8 č-m | planirano |
| **443** | **Merač** sa istim trakama VRAM, RAM i DISK, i animiranom **munjom** koja raste sa opterećenjem procesora i grafičke kartice (mirna slika kad je uključeno *Smanjeno kretanje*) | MUI animirane slike i merači (Amiga, 1990-te, treba proveriti); merač memorije u Workbench-u (Amiga, 1985) | 0,7 č-m | planirano |
| 194 do 197 | Pero u tri režima, izvoz u HTML, PDF, EPUB | Dreamweaver (1997), YAM uređivač (Amiga, 1995) | 8 č-m | planirano |

### Grupa 3: čuvanje podataka, i pomoć uvek sveža

| Koraci | Šta | Inspirisano (platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 361 do 365 | **Bekap** (DeLorean; ime se preispituje): jedan fajl, vraćanje sa slikom prošlosti, particija za spas | Apple Time Machine (2007), Amiga programi za bekap (treba proveriti) | 12 č-m | planirano |
| 277 do 278 | `ENV:` i `ENVARC:` po programu sa deset verzija i bekapom | AmigaOS `ENV:`/`ENVARC:` (1990) | 3 č-m | deo u Neo DOS-u gotov (134 do 136) |
| 279 do 280 | Obnova sa jednim dugmetom i diferencijalna ažuriranja | Grunch (MorphOS, oko 2012) | 5 č-m | planirano |
| uvek | Pomoć, tutorijal i *Ako dolaziš sa…* ažuriraju se sa svakom promenom (pravilo vlasnika, 29. novembar 2026) | | u svakom koraku | pravilo |

### Grupa 4: teme i skinovi

Sada mali preview; HTML demoi i videi samo na prekretnicama.

| Koraci | Šta | Inspirisano (platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 267, 285 | Ostatak **ICE Look-a** (šare Q3, slobodne stavke Q6, ICE sto Q7, font Neo QL Q8, pokazivač Q9, zvuci Q10, tasteri Q11; rano izdanje je korak 149), SymbOS Look, pravila ICE-a u tamnoj i kontrastnoj temi | QL ICE (Eidersoft, 1985), QJump Pointer Environment (1986), SymbOS (2006) | 1,5 č-m | planirano |
| 375 | Ne koristi se: restart za ICE Look prvo planiran ovde prebačen je u korak 149 | | | prebačeno |
| 304 do 309 | Ambient, Workbench (AROS), AmigaOS 4, Zlatni ormarić, GEOS, Spectrum | MorphOS, AmigaOS 3.1 (1994), AmigaOS 4.1 (2008), Neo Geo (1990), GEOS (1986), ZX Spectrum 128 (1986) | 5 č-m | planirano |
| 316 do 324 | Grey Office, Glass, Retro Window, Clear Grey, Soft Dock, Frost, GEM, MiNT, Press Desk | Windows NT 4.0 (1996), Vista (2007), MATE (2011), Zorin OS (2009), Deepin (2015), Atari GEM (1985), Calamus (1987) | 6 č-m | planirano (145 je preview) |
| 312, 328 | Skinovi CD plejera (Platinum, CDTV, CD32, 3DO) i muzičkog vidžeta | 3DO (1993), CDTV (1991), Winamp (1997) | 2 č-m | planirano |
| 370 do 371 | Pokazivač po temi, 1x, 2x, 3x, uređivač | Amiga uređivač pokazivača (1985) | 2 č-m | planirano (143 je prvi deo) |
| **439** | **Centrala tema**: detaljna podešavanja i prilagođavanje svakog izgleda, sa malim, jednostavnim **uređivačem tema** (boje, gedžeti) koji ima **uređivač ikona** i **uređivač piksela**; za detaljan rad zamenjuje izbor iz koraka 148 | Amiga IconEdit (Workbench, 1985); Kaleidoscope (Mac OS, 1990-te); Appearance Manager (Mac OS 8, 1997) | 3 č-m | planirano |
| **440** | **Vremeplov OS-a i konzola**: jedan klik pretvara ceo sto u izgled klasičnog sistema ili ere konzola (QL, Amiga, Atari, Mac, Neo Geo i ostali), **sve funkcije ostaju**; to je samo izgled, preko koraka 438, a bekap (korak 361) čuva izabrani izgled sa tvojim podešavanjima | Neo-ova ideja; Kaleidoscope (Mac OS, 1990-te) | 1 č-m | planirano |
| **441** | **Teme daju skinove sistemskim programima**: tema može da nosi skinove za Gramofon (prvo muzički plejer), režim diska, Merač i Digitron, i **jednu svoju muzičku vizuelizaciju** u svom stilu (QL trake papira i mastila, Amiga copper trake, zlatne varnice Neo Geo-a) | Winamp skinovi (1997); Winamp AVS (2000); MilkDrop (2001); projectM (2003) | 2,5 č-m | planirano |
| 376 do 381 | Konzolni izgledi, skinovi Arkadne sale, podrška za konzole | vidi [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md) K27 do K29 | vidi tu stranu | planirano |
| 572 do 576 | Kristal izgled DJ Nicka (uz pismenu dozvolu), izgled po programu u Centrali tema, Tačkasti izgled sa svetlećom trakom na Traci, jaje `VOODOO`, slogan dana ([ADDITIONS-REVIEW.sr.md](ADDITIONS-REVIEW.sr.md)) | Crystal tema DJ Nicka (AmigaOS 4, 2013), MUI (Amiga, 1993), Nothing Phone (1) (2022), 3dfx Voodoo (1996), reklame Commodore i Atari (1980-te) | 4 č-m | planirano |

### Grupa 5: napredne ideje i moderne inspiracije

Redosled unutar grupe: prvo ono što drugi delovi traže (Plan 9 `p9fs` pre Gostiju, Neo Kit pre Pametnog spuštanja).

| Koraci | Šta | Inspirisano (platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 355 do 360 | Prozor u moj Neo, Kućni server, Gosti, Čuvar sistema (pali drajveri se ponovo pokreću), Neo recept, Boje poverenja, kartica dozvola, titlovi uživo | Friend OS (2014), FlowOS (2020-te), HexOS (2024), AnyVM, MINIX 3 (2005), Redox (2015), Theseus (2020), NixOS (2003), Qubes OS (2012), Fuchsia (2016) | 11,5 č-m | planirano |
| 160 do 167 | `p9fs`, imenski prostori, Neo Vodoinstalater | Plan 9 (Bell Labs, 1992) | 6 č-m | planirano |
| 190 do 193 | Pametno spuštanje, Polica | NeXTSTEP Shelf (1989), RISC OS prevlačenje (1987) | 4 č-m (procena ove strane) | planirano |
| 345 do 354 | Atari ideje, p.OS sređivanje, Amithlon klasična sesija, Neo svuda | Atari TOS (1985), FreeMiNT (1998), p.OS (1990-te), Amithlon (2002), Amiga Anywhere (2000-te) | 29 č-m | planirano |
| 337 do 338 | Neo za retro PC (rani x86_64, Core 2, stariji ARM) | | 4 č-m | planirano |
| 233 do 244 | AxRT (233, AROS programi kao Neo programi, posle Linux kutije), meni pri startu, Startup Editor, Stack & Tile, most za skripte, mrežna štampa, spojene fascikle | Haiku Stack & Tile (2010), ARexx (1987), Plan 9 union mounts (1992) | 22 č-m | planirano |
| 245 do 250 | Neo DOS: `#?`, `ASSIGN`, `ASK`, `MOUNT SSH:`, `PING` | AmigaDOS (1985), MorphOS (2000-te) | 5 č-m | planirano |
| 251 do 257 | Dva veb motora, FinalBurn Neo, režim piksel arta, Gramofon Produkcija, Zaključaj fasciklu | FinalBurn Neo (2019), Deluxe Paint (1985) | 16 č-m | planirano |
| 258 do 266, 268 do 269 | Neo BASIC | SuperBASIC (QL, 1984), Toolkit II (1986), NextBASIC (2017), BASIC 65 (2020), SymbOS (2006) | 19 č-m | planirano |
| 270 do 273 | Moduli provereni pre upotrebe, grupe zadataka | OS-9 (Microware, 1979) | 6 č-m | planirano |
| 274 do 276, 281 do 284 | `NIL:`, `PIPE:`, `TCP:`, `SPEAK`, AutoTune, čuvari ekrana, vidžet vesti | AmigaDOS handleri (1985), AmRSS (Amiga), Amiga `SPEAK:` (1985) | 10 č-m | planirano |
| 286 do 291 | Video: FFV1, proksi, AV1 na Arc-u, *Pretvori u…* | Cinelerra (2002), DaVinci Resolve (2010-te), MovieShop (Amiga, 1995) | 9 č-m | planirano |
| 292 do 297 | Arkadna sala | Neo Geo (1990), 3DO (1993), CD32 (1993), EmulationStation (2012), Attract-Mode (2013) | 8 č-m | planirano |
| 310 do 311, 313 do 315 | Režim diska u Gramofonu | 3DO CD Player (1993), CDTV (1991), VLM (Jaguar CD, 1995) | 5 č-m | planirano |
| 325 do 327, 329 do 330, 332 | Režim vidžeta, multimedijalni tasteri, glasovne komande, pro zvučne kartice | BeOS Replicants (1998), Android vidžeti (2009), Apple Pro Keyboard (2000) | 11 č-m | planirano |
| 174 do 189 | Hvatač snova, programi Zajedno, Školska klupa, Vreme, Kolekcija, Spectrum kutija | mape uma, OBS (2012), Jitsi (2003), Mixxx (2001), FreeTube (2018) | 34 č-m | planirano |
| 198 do 205 | Pismo, Razgovor, živi fajlovi, prikaz razreda u Školskoj klupi | YAM (Amiga, 1995), Iris (MorphOS, 2008), WookieChat (Amiga), LocalSend (2022), Veyon | 16 č-m | planirano |
| 210 do 214 | Mapa | Organic Maps (2021), OpenStreetMap (2004) | 10 č-m | planirano |
| 215 do 221 | Montiranje ISO-a desnim klikom, traka putanje, Isečci, emulacija u prozoru | MorphOS (2000-te) | 9 č-m | planirano |
| još bez broja | Više monitora i video zidovi | | 18 č-m | planirano |
| još bez broja | AmigaOS skup funkcija (AROS sloj, Zune, Wanderer, Directory Opus 5, FS-UAE) | AmigaOS (1985 do 1994), AROS (1995) | 106 č-m | planirano |
| još bez broja | Klasični Mac izgled i softver | System 7 (Apple, 1991), Lisa (1983) | 13 č-m | planirano |
| 577 do 581 | Dan bez mreže i Papir izgled, kalendar sa zumom vremena, strana Energija u Meteru, Warp3D i MiniGL u Amiga sloju, ARM profil Neo Svuda (netestiran dok se ne javi ARM tester) ([ADDITIONS-REVIEW.sr.md](ADDITIONS-REVIEW.sr.md)) | Mudita Pure (2021), BALMUDA Phone (2021), Puma Phone (2010), Warp3D (Haage & Partner, 1998), OLPC XO (2007), Kiwix (2007), Endless OS (2016) | 10 č-m | planirano |

### Na samom kraju: zvuk i pokret za svaku temu

Po vlasnikovoj želji (3. decembar 2026) ovi koraci dolaze **posle svega ostalog na ovoj strani**. Detalji u [THEME-SOUND-MOTION.sr.md](THEME-SOUND-MOTION.sr.md).

| Koraci | Šta | Inspirisano (platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 600 do 608 | Animacije za svaku temu: sloj animacija, pa Jugonostalgija (auto koji se gura, glasanje radničkog saveta, Galaksija palete), ćirilična tema (prase koje rumeni na ražnju, Kolo), Roots (Gramofon na 33 i 45), Mesingana radionica (zupčanici, para), Retrofutura (linije skeniranja, stranice zina), Neo srebrni (Platinasta lopta), ICE Look (QL palete, Microdrive), po jedan komplet za svaku ostalu temu | Galaksija (1983), Boing Ball (Amiga, 1984), Sinclair QL (1984), steampunk (1987), Technics SL-1200 (1972) | 5,1 č-m | planirano |
| 609 do 610 | Kompleti zvukova za svaku temu i animacije koje prate muziku | AHI (Amiga, 1996), PipeWire (2017) | 2,5 č-m | **može da počne: prvi deo audio drajvera (korak 146) je urađen**, sada nije u planu |
| 611 | Pomoć SR i EN, demo kartica, video na prekretnici | | 0,3 č-m | planirano |
| 612 | **Animirane pozadine za izglede** (eye candy, vlasnikova želja od 3. decembra 2026): pozadina koja se polako pomera za svaki izgled (svetlo koje plovi u Neo Srebru, QL skeniranje u ICE-u, palma i brazde ploče u Roots-u, kolo u ćiriličnom izgledu), po GPU klasi (mirno na klasi 0 i na bateriji, profil Mirno se malo pomera), stavka menija i pull-down stavka; dolazi **poslednja, posle ostalih koraka**, po vlasnikovom pravilu | pozadine Amiga Workbench-a (1985), Windows DreamScene (2007), KDE animirane pozadine (2008) | 1,5 č-m | planirano, na kraju |
| 616 | **Topli restart (kexec) i RAD: na disku** (vlasnik, 10. decembar 2026): Neo se restartuje bez BIOS-a, pa RAD: ostaje na PC-jevima koji brišu memoriju (ECC); Ponovo (BIOS) u Neo meniju, `RESTART FULL`, GRUB stavka; RAD: u DH0:radkeep/ pri gašenju kad je DH0: disk | kexec (Linux, 2005), Amigin topli reset sa RAD: (1988), Windows 8 brzo pokretanje (2012) | 0,6 č-m | gotovo u QEMU-u, PR od 10. decembra 2026; pravi PC: REAL-PC-TEST 4ai |
| 615 | **Dugme za jezik na Traci** (vlasnikov test S-154, 4. decembar 2026): jezik dobija svoje dugme na jedan klik (S·E, ENG, SRP, СРП) levo od Dijane, sat pokazuje datum; i u Neo meniju, Izgledu i meniju na desni klik | traka jezika (Windows XP, 2001), meni unosa (Mac OS X, 2001) | 0,25 č-m | gotovo, PR od 4. decembra 2026 |
| 613 | **Meni na desni klik, jedan za ceo sistem** (vlasnik, 3. decembar 2026: „unesi ih i kodiraj ih obavezno”): desni klik na radnu površinu, prozor, fajl u Ormaru, dugme na Traci ili pločicu otvara mali meni sa onim što se tu može; programi i sistemske usluge dodaju svoje stavke (Otvori, Info, Crunch, Mount, Pretvori u…, Prevedi); sa tastature taster Menu i Shift+F10. Koraci 215, 290 i 510 kače svoje stavke na njega | meniji desnog tastera na Workbench-u (Amiga, 1985), kontekstni meni (Windows 95, 1995), meni Services (NeXTSTEP, 1989) | 2 č-m | prvi deo urađen (3. decembar 2026): meni radne površine, meni prozora, taster Menu i Shift+F10; stavke iz Ormara i programa (Otvori, Info, Crunch, Prevedi) dolaze sa njima |
| 614 | **Traka menija na vrhu ekrana, kao na Amigi i Mac-u** (vlasnik, 3. decembar 2026): meniji programa koji je ispred u jednoj traci na vrhu (Neo, Datoteka, Uredi, Pogled, Prozor, Pomoć), otvaraju se klikom ili, kao na Amigi, držanjem desnog tastera; Dijanin ugao levo, sat i jezik desno u izgledima koji to žele; pull-down pravilo od 3. decembra 2026 (svaka funkcija dobija pull-down stavku) dobija svoje mesto ovde; podešavanje ostavlja samo Traku za one koji to više vole | meniji u naslovnoj traci ekrana na Workbench-u (Amiga, 1985), traka menija Macintosha (1984), GEM (Atari ST, 1985), BeOS Deskbar (1998) | 3 č-m | prvi deo urađen (3. decembar 2026): Neo, Prozor, Izgled, Pomoć gore, klik ili držanje desnog tastera, ime prednjeg prozora desno, `SETENV menubar off`; menije samih programa (Fajl, Uredi) dobijamo kad ih programi pošalju |
| 620 do 623 | **Izbor stanara u Neo meniju** (vlasnik, 10. decembar 2026: „svi stanari, neka bude mogućnost izbora u meniju”): 620 izbor stanara (Neo meni › Stanar i pull-down Podešavanja › Stanar: Dijana, Prasence mangulica, Mačka, Šimpanza, bez stanara; čuva se u `ENV:resident`; logo sistema prati izbor, korak 624); 621 **Prasence mangulica** (kovrdžavo, njuška fajlove kao tartufe, valja se u Kanti, nakostreši se pri grešci); 622 **Mačka** (spava na Traci, juri kursor, prede kad je posao gotov); 623 **Šimpanza** (nosi alat, „popravlja” stvari, za Neo DOS i Alatnicu). Sve crtamo mi, istih sedam stanja kao Dijana, svoj detalj trake napretka (PB7), isključeno uz *Mir* i *Manje pokreta* ([RESIDENTS.sr.md](RESIDENTS.sr.md)) | Clippy i Office pomoćnici (Office 97, 1997), Neko (Mac, 1989), BonziBuddy (Windows, 1999, suprotno od onoga što hoćemo: bez reklama, bez podataka), Tamagotchi (1996) | 3,5 č-m | planirano, nije kodirano |
| 624 | **Logo prati stanara** (vlasnik, 10. decembar 2026: „logo se menja zavisno od odabranog stanara, treba kodirati i slike”): za svakog stanara (Dijana, Prasence mangulica, Mačka, Šimpanza) crtamo i kodiramo komplet logoa: A, glava stanara u platinastom disku sa plavom orbitom (glava na Traci, Neo meni, O sistemu, Pomoć); C, piksel verzija 64 x 64 za ekran pri paljenju; NB monogram (favicon) ostaje isti za sve. SVG i piksel listovi u `assets/residents/<ime>/`, pravi ih skripta kao `make-dijana.py`; sistem bira komplet iz `ENV:resident`. Kad je izabrano *bez stanara*, prikazuje se NB monogram. Javni brend projekta (README, sajt, promo) ostaje Dijana | Clippy koji se menja u druge Office pomoćnike (Office 97, 1997), avatari korisnika na Mac ekranu za prijavu (Mac OS X, 2001) | 1 č-m | planirano, nije kodirano |

### Osnove hardvera: mreža, Bluetooth, HDR, štampa, fontovi, Wayland i najnoviji čipovi (koraci 626 do 634)

Vlasnik je tražio (4. i 10. decembar 2026): drajveri za Wi-Fi i LAN su obavezni, prvo na x86_64, pa na ARM-u; i *„ubaci HDR, punu BT podršku, PCL, kutak za Wi-Fi, fontove”*, Wayland za Linux programe, i optimizacije za najnovije Intel i AMD procesore i najnovije grafičke kartice (koraci 633 i 634, na kraju 1.0). Sami LAN i Wi-Fi drajveri su **korak 625** (prvi deo kodiran, vidi [NETWORK-DATA.sr.md](NETWORK-DATA.sr.md)); koraci ispod se oslanjaju na njega. Dolaze **posle tekućeg reda** (prvo se završe otvorene niti) i pre pregleda specifikacije ploče. Bez novih programa: svaka stavka živi u programu ili servisu koji je već u planu (Podešavanja, Traka, Neo RTG, `PRT:`, Linux kutija), i svaka dobija ikonu ili mesto u Neo meniju plus stavku u pull-down meniju. Prvo x86_64, ARM kao stub koji mora da se izgradi (ARM ostaje „neisprobano” dok se ARM tester ne javi).

| Korak | Šta | Inspirisano (izvor, platforma, godina) | Oko | Stanje |
| --- | --- | --- | --- | --- |
| 626 | **Kutak za Wi-Fi**: mrežni kutak na Traci i u Podešavanja › Mreža (Neo meni › Mreža, pull-down Podešavanja › Mreža): lista mreža sa crticama signala, polje za lozinku, *Poveži se samo*, žična i bežična u jednoj listi (drajveri iz koraka 625), režim aviona; Neo DOS `NET` i `WIFI` (`WIFI LIST`, `WIFI JOIN`); Dijana njuška kad signal padne | Mac OS AirPort meni (Apple, 1999); Windows mrežni panel (Windows 7, 2009); NetworkManager aplet (GNOME, 2004) | 1 č-m | u planu |
| 627 | **Bluetooth drajver, deo 1**: HCI preko USB-a (i UART na Pi 5), traženje, uparivanje, zaboravljanje, BLE i klasični; tastature, miševi i gejmpedovi (HID preko GATT-a i klasični HID; prvi cilj vlasnikovi Razer uređaji u Bluetooth režimu); adapteri koji se već nalaze i imenuju (korak 120) počinju da rade | BlueZ (Linux, 2001); Mac OS X Bluetooth Setup Assistant (Apple, 2002) | 2,5 č-m | u planu |
| 628 | **Bluetooth, puna podrška**: zvuk (A2DP sa SBC, AAC i LDAC, slušalice HFP) kroz zvučni servis (korak 146, Sonic Weapon), medijski tasteri (AVRCP), slanje fajlova (OBEX) u Pero i Kabinet, Podešavanja › Bluetooth i Bluetooth ikona na Traci; razmena u Košnici (Bluetooth bez interneta) ga koristi | BlueZ i PipeWire (Linux, 2001 i 2017); Android Bluetooth deljenje (Google, 2009) | 2 č-m | u planu |
| 629 | **HDR na ekranu**: HDR profil Neo RTG-a (korak 335) uključen za monitore čiji EDID kaže HDR10 (PQ) ili HLG: 10-bitni izlaz, radni sto crtan u SDR-u i preslikan u HDR na nivou bele koji izabereš, HDR video i slike prikazani kao HDR, Podešavanja › Ekran › HDR sa razlogom kad je zasivljeno (kartica, kabl, monitor); prvo Intel Arc B580 | Windows HDR (Windows 10, 2017); KDE Plasma HDR (KDE, 2024); macOS EDR (Apple, 2019) | 2 č-m | u planu |
| 630 | **PCL za laserske štampače**: PCL 5 i PCL 6 (PCL XL) izlaz u servisu za štampu, za laserske štampače koji ne govore IPP Everywhere (mrežna štampa, koraci 233 do 244): strane iz Neo Kit-a postaju PCL raster, šalju se preko USB-a ili mreže (port 9100); dvostrana štampa, fioke i štednja tonera; štampač se pojavi kao `PRT:` ikona (Neo meni › Štampači, pull-down Fajl › Štampaj); sopstveni Rust pisač, Ghostscript samo kao opcioni paket | HP PCL (Hewlett-Packard, 1984); Amiga drajveri štampača u `DEVS:printers` (Amiga, 1985); CUPS (Apple, 1999) | 1,5 č-m | u planu |
| 631 | **Osnovni fontovi**: **DejaVu** (Sans, Serif, Mono; licenca Bitstream Vera sa izmenama u javnom vlasništvu) i **Liberation** (Sans, Serif, Mono, metrički jednaki Arial, Times New Roman i Courier New, pa DOCX i ODT dokumenti zadrže raspored; SIL Open Font License 1.1); oba nose **srpsku ćirilicu i latinicu** (č, ć, đ, š, ž; љ, њ, ђ, ћ, џ); srpski kurzivni oblici б, г, д, п, т (osobina `locl`) proveravaju se u svakom, a gde ih jedan nema, sistem koristi drugi; Podešavanja › Fontovi i Neo DOS `FONTS`; font radnog stola 8 x 16 već potiče od DejaVu Sans Mono | DejaVu (2004); Liberation (Red Hat, 2007); Amiga fioka `FONTS:` (1985) | 1 č-m | u planu |
| 632 | **Wayland u Linux kutiji**: Linux programi u kutiji pričaju Wayland sa Neo kompozitorom, svaki prozor kao Neo prozor sa Neo naslovnom trakom; **Xwayland** kao rezerva za starije X11 programe; kopiraj-nalepi i prevlačenje preko granice | Wayland (Kristian Høgsberg, Linux, 2008); Xwayland (X.Org, 2014); Haiku Wayland sloj (Haiku, 2023) | 2 č-m | u planu |
| 633 | **Podešeno za najnovije procesore**: profili po porodici čipova za najnovije Intel (Core Ultra, Xeon) i AMD (Zen 4, Zen 5, Threadripper, EPYC) procesore, preko CPU profila (koraci 495 do 503): kernel i servisi izgrađeni za x86-64 nivoe v2, v3 i v4, birani pri pokretanju po onome što procesor kaže da ima (CPUID), nove instrukcije (AVX2, AVX-512, AVX10, AMX, SHA i AES) koriste se tek posle te provere, uz sigurnu rezervu; velika i mala jezgra (P i E jezgra, Zen 5c) dobijaju prave poslove; Podešavanja › Procesor pokazuje profil sa razlogom; Neo DOS `CPU` | x86-64 nivoi mikroarhitekture (AMD, Intel, Red Hat, SUSE, 2020); glibc hwcaps (Linux, 2020); Clear Linux (Intel, 2015); CachyOS (Linux, 2021); Amiga 68020/68040 optimizovane verzije (1990-te) | 2 č-m | u planu |
| 634 | **Podešeno za najnovije grafičke kartice**: Neo RTG profili (korak 335) za najnovije kartice, prvo Intel Arc B580 (Xe2), pa AMD RDNA 3 i RDNA 4 i NVIDIA kroz otvorene drajvere: najbolja rezolucija, osvežavanje, dubina boje, HDR i klasa efekata po kartici, hardversko dekodiranje i kodiranje videa, Resizable BAR; Podešavanja › Ekran › Profil kartice; kartica koja još nije poznata pada na siguran profil | Picasso96 drajveri kartica (Amiga, 1996); Mesa drajveri po kartici (Linux, 2010-te); GeForce i Adrenalin profili za igre (NVIDIA, AMD, 2010-te) | 3 č-m | u planu |
| | **Koraci 626 do 634** | | **17 č-m** | |

Srpski ugao: kutak za Wi-Fi i Bluetooth panel govore srpsku latinicu i ćirilicu od prvog dana; fontovi sa pravim srpskim kurzivnim б, г, д, п, т; Dijanina rečenica kad se mreža vrati: *„Ima mreže!”*. LAN i Wi-Fi dolaze pre pregleda specifikacije ploče (vlasnikovo pravilo od 4. decembra 2026).

### Grupa 6: odvojeno, ne ulazi u račun za 1.0

- **Konceptni hardver**: Neo 500, 2000 i 4000, NeoPocket, FPGA čipovi. Vizija za budućnost, nikad prepreka za OS ([CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md)).
- **Integracija sa Claude-om**: daleka budućnost, nije zagarantovano.
- **AxRT** za AROS programe prešao je u osnovni Lite 10. decembra 2026, korak 233 u grupi 5.
- **Verzija 1.2, u planu** (vlasnik, 10. decembar 2026): posle 1.0 i 1.1, redom iz tabele:

| Stavka | Raniji cilj |
| --- | --- |
| Promena jezika uživo u svakom otvorenom prozoru | 1.5, najkasnije 2.0 |
| Neo Studio, Cut, Broadcast (P2), strim kroz više Neo računara u kući | 1.5 |
| Neo Oživi za stare x86 i ARM računare | 1.5 |
| ReactOS kutija (eksperimentalno) | 2.0 |
| Lite na telefonima (eksperimentalno) | 2.0 |
| Izvoz iz Neo Studija za Android i iOS | 2.0 |
| **Steam u Linux kutiji**, korisnik ga instalira sam (vlasnik, 10. decembar 2026): Valve-ova licenca ne dozvoljava da Steam isporučimo na ISO-u, pa stavka menija (Neo meni › Igre › Nabavi Steam, pull-down Arkada › Nabavi Steam) samo preuzme Valve-ov instaler; igre rade kroz Proton; prvo treba GPU podrška iz koraka 333 do 336 i 634. *Inspirisano: Valve Steam za Linux (2013), Proton (Valve, 2018).* | novo, posle koraka 634 |

- **Igre domaće u Neou**: 1.1, koraci 566 do 571, oko 24 č-m. U 1.0 Open Games Pack (polica strategija, koraci 560 do 565) radi bez promena u Linux kutiji; 1.1 ga prenosi domaće kroz SDL na Neo Kitu ([GAMES.sr.md](GAMES.sr.md)).
- **Neo Retro i686** (32-bitni PC): samo ideja.
- **Pregledač u 1.2: Chromium kao prvi web motor** (vlasnik, 10. decembar 2026). Veb danas drže sajtovi optimizovani za Chrome, pa u 1.2 Pregledač stranice prvo otvara Chromium-om; WebKit i Servo ili Gecko ostaju kao dodatni motori po kartici. Još bez broja koraka i van računa za 1.0 i 1.1; koraci 251 do 257 ostaju isti. Parola za promociju: *End of Web Wars* (Kraj ratova pregledača). Inspirisano sa: Microsoft Edge na Chromium-u (2020), Vivaldi (2016), Odyssey Web Browser (MorphOS, 2008).
- **ARM (Raspberry Pi 5)**: ARM grana ima netestiran, nepopravljen kernel panic; ARM greške ostaju „netestirano, nepopravljeno” dok se ne javi neko ko testira na ARM-u.

## Inspiracije → koraci

Svaka inspiracija koja je u planu, sa koracima koji je koriste. Godine i autori označeni sa „treba proveriti” na tematskim stranama ostaju takvi i ovde.

| Izvor | Platforma | Godina | Koraci | Grupa |
| --- | --- | --- | --- | --- |
| AmigaOS Exec, zadaci i poruke | Amiga | 1985 | niti na svakom procesoru, 206, 268 do 269 | 1, 2, 5 |
| Reset Ctrl+Amiga+Amiga | Amiga | 1985 | 138 | 1 |
| Guru Meditation | Amiga | 1985 | 144 | 1 |
| `T:` u `RAM:` | Amiga | 1985 | 141 | 1 |
| `ENV:` i `ENVARC:` | AmigaOS 2.0 | 1990 | 134 do 136 (gotovo), 148, 277 do 278 | 1, 3 |
| `$VER:` i `VERSION` | AmigaOS | 1985, 1990 | 137 (gotovo) | gotovo |
| AmigaDOS handleri `NIL:`, `PIPE:`, `SPEAK:` | Amiga | 1985 | 274 do 276 | 5 |
| AmigaDOS `ASSIGN`, `#?`, šabloni | Amiga | 1985 | 245 do 250 | 5 |
| Povlačenje ekrana, klizanje u Traku | Amiga | 1985 | 128 do 129 (gotovo) | gotovo |
| Early Startup Control | Amiga Kickstart 2.0 | 1990 | **148** | 1 |
| AmigaGuide | Amiga | 1992 | 142, 366 do 369 | 1, 2 |
| Locale | AmigaOS 2.1 | 1992 | 372 do 374 | 2 |
| AHI | Amiga | 1996 | 146, 331 do 332 | 1, 5 |
| CyberGraphX, Picasso96 (RTG) | Amiga | 1995, 1996 | 333 do 336 | 1 |
| FFS, SFS, PFS3 | Amiga | 1988, 1998, 1990-te | 339 do 344 | 1 |
| MUI, MagicWB | Amiga | 1993 | 222 do 228 | 2 |
| Workbench 3.1, AROS | Amiga, otvoreni kod | 1994, 1995 | 305 | 4 |
| AmigaOS 4.1, Reaction | Amiga | 2008 | 304 | 4 |
| ARexx | Amiga | 1987 | 233 do 244 | 5 |
| YAM, WookieChat | Amiga | 1995, 2000-te | 198 do 202 | 5 |
| MovieShop, VLab Motion | Amiga | 1995 | 286 do 291 | 5 |
| CDTV, CD32 | Amiga | 1991, 1993 | 292 do 297, 310 do 315 | 4, 5 |
| AmigaOS skup funkcija (Zune, Wanderer, DOpus 5, FS-UAE) | Amiga | 1985 do 1994 | još bez broja | 5 |
| Ambient, Grunch, Iris, montiranje ISO-a, Isečci | MorphOS | 2000-te, oko 2012 | 215 do 221, 279 do 280, 304 | 3, 4, 5 |
| p.OS, Amithlon, Amiga Anywhere | Amiga | 1990-te, 2002, 2000-te | 351 do 354 | 5 |
| SuperBASIC, QDOS tasteri | Sinclair QL | 1984 | 258 do 266 | 5 |
| QL dugme za reset | Sinclair QL | 1984 | **149** | 1 |
| ICE | Sinclair QL | 1985 | **149**, 267, 285 | 1, 4 |
| Pointer Environment | Sinclair QL | 1986 | **149**, 267 | 1, 4 |
| Meni sesije na ekranu za prijavu | Linux (GDM, LightDM) | 2000-te | **148**, **438** | 1 |
| Vraćanje sesije, Resume | GNOME, KDE, Mac OS X | 2000-te, 2011 | **438** | 1 |
| AmigaDOS `AVAIL` (CHIP i FAST) | Amiga | 1985 | **442** | 1 |
| MUI animirane slike, merač u Workbench-u | Amiga | 1985, 1990-te | **443** | 2 |
| IconEdit, Kaleidoscope, Appearance Manager | Amiga, Mac OS | 1985, 1990-te, 1997 | **439**, **440** | 4 |
| Winamp skinovi i AVS, MilkDrop, projectM | Windows, Linux | 1997 do 2003 | **441** | 4 |
| Toolkit II | Sinclair QL | 1986 | 258 do 266 | 5 |
| ZX Spectrum 128, Spectrum Next, NextBASIC | Sinclair, Spectrum Next | 1986, 2017 | 258 do 266, 308 | 4, 5 |
| BASIC 65 | MEGA65 | 2020 | 258 do 266 | 5 |
| SymbOS | Amstrad CPC | 2006 | 267, 269 | 4, 5 |
| GEOS | Commodore 64 | 1986 | 307 | 4 |
| OS-9 | Microware | 1979 | 270 do 273 | 5 |
| Atari TOS i GEM, FreeMiNT, N.AES, Calamus | Atari ST | 1985, 1998, 1987 | 322 do 324, 345 do 350 | 4, 5 |
| Lisa Office System, System 7, Platinum | Apple | 1983, 1991, 1997 | 139, Neo Srebro, Prvi sto | 1, 4 |
| Time Machine | Apple | 2007 | 361 do 365 | 3 |
| Pro Keyboard multimedijalni tasteri | Apple | 2000 | 329 do 330 | 5 |
| BeOS Replicants, Deskbar | BeOS | 1998, 1996 | 147, 206 do 209, 325 do 327 | 1, 2, 5 |
| Haiku Stack & Tile | Haiku | 2010 | 233 do 244 | 5 |
| RISC OS iconbar, greške, prevlačenje | Acorn | 1987 | 144, 190 do 193, 206 do 209 | 1, 2, 5 |
| NeXTSTEP Shelf | NeXT | 1989 | 190 do 193 | 5 |
| Plan 9 | Bell Labs | 1992 | 160 do 167, 298 do 303 | 1, 5 |
| io_uring | Linux | 2019 | 298 do 303 | 1 |
| ALSA, PipeWire | Linux | 1998, 2017 | 146, 331 | 1 |
| GNOME 2, MATE, Zorin OS, Ubuntu Dock, Deepin | Linux | 2002 do 2017 | 145, 319 do 321 | 1, 4 |
| Windows NT 4.0, 2000, 3.1, 95, ME, Vista, 7 | Microsoft | 1992 do 2009 | 145, 316 do 318 | 1, 4 |
| Neo Geo MVS i AES | SNK | 1990 | 292 do 297, 306 | 4, 5 |
| 3DO | The 3DO Company | 1993 | 292 do 297, 310 do 315 | 4, 5 |
| EmulationStation, Attract-Mode | Linux | 2012, 2013 | 292 do 297 | 5 |
| Winamp, AmigaAMP | Windows, Amiga | 1997 | 327 do 328 | 4, 5 |
| Android vidžeti, Live Caption | Google | 2009, 2019 | 325, 360 | 5 |
| Friend OS, FlowOS | veb | 2014, 2020-te | 355 | 5 |
| HexOS | Eshtek | 2024 | 356 | 5 |
| AnyVM | | 2020-te | 357 | 5 |
| MINIX 3, Redox, Theseus | | 2005, 2015, 2020 | 358 | 5 |
| NixOS | | 2003 | 358 | 5 |
| Qubes OS | | 2012 | 359 | 5 |
| Fuchsia | Google | 2016 | 359 | 5 |
| Dreamweaver, MetalWeb, RocketCake | | 1997, 2000-te | 194 do 197 | 2 |
| LocalSend, Veyon | | 2022, 2010-te | 201 do 205 | 5 |
| Organic Maps, OpenStreetMap | | 2021, 2004 | 210 do 214 | 5 |
| Cinelerra, DaVinci Resolve | Linux, Blackmagic | 2002, 2010-te | 286 do 291 | 5 |
| WCAG 2.0, AT-SPI2 i Orca | W3C, GNOME | 2008 | 150 do 159 | 2 |
| Flatpak | Linux | 2015 | 168 do 173 | 2 |
| fwupd | Linux | 2015 | 229 do 232 | 2 |

## Novo: ICE Look ide rano, sa izborom izgleda i svojim Restartom (koraci 148 i 149)

Vlasnik je pitao (29. novembra 2026): *„Gde je moja QL tema i restart u njemu?”* a zatim tražio: *„Prebaci ICE Look znatno bliže onome što mogu da stignem u skorašnjim koracima, pre theme editora i centralnog, kao potpuno opcioni GUI selektor privremeni. Linux beše posle relogovanja može da promeni GUI.”*

**Gde je QL tema.** To je **ICE Look** ([THEMES.sr.md](THEMES.sr.md), delovi Q1 do Q11). Bila je planirana za korak 267, posle Neo Kit-a i fajla teme. Do danas **nije imala svoj restart**: Restart iz koraka 138 radi u svakom izgledu, ali ga ništa nije crtalo na QL način.

**Šta se menja, jednostavno rečeno.**

1. **Korak 148, izbor izgleda.** Kad se NBPOS pali, pre stola, mali prozor može da ponudi dva izgleda: *Neo Srebro* (uobičajeni) i *ICE Look*. Biraš strelicama ili mišem; ako ništa ne uradiš, posle 3 sekunde kreće poslednji izbor. Izbor se upisuje u `ENVARC:look`, pa se pamti. Može i iz Neo DOS-a: `SETENV look ice SAVE`. Kao na Linux ekranu za prijavu, gde biraš radno okruženje za sledeću sesiju, **novi izgled važi posle restarta** (korak 138) ili *Ponovo pokreni sto*; dok radiš, ništa se ne menja. Potpuno je izborno (isključuje se sa `SETENV lookchooser off SAVE`) i privremeno: kasnije njegovo mesto zauzimaju uređivač tema i centralni menadžer tema (koraci 224 i 309).
2. **Korak 149, rano izdanje ICE Look-a.** Boje stola, danas fiksne u programu, postaju mali zapis palete sa dva unosa, Neo Srebro i ICE Look. ICE Look donosi boje papira, mastila, trake i okvira, palete ICE 4 i ICE 8, četvrtaste prozore sa okvirom u boji i gedžete Pomeri, Veličina, Uspavaj i Esc nacrtane u QL stilu. Ostatak ICE Look-a (šare, ICE sto, font Neo QL, zvuci) ostaje u koraku 267.
3. **Restart u ICE Look-u (deo Q12).** Stavka **RESET** u ICE traci stola, mali kvadrat u boji trake, po dugmetu za reset sa strane Sinclair QL-a (1984). Klik postavlja isto pitanje kao Restart u Neo meniju (korak 138), nacrtano kao QL prozor sa informacijom: *Restart*, *Ugasi*, *Otkaži*. Tasteri su isti u svakom izgledu: **Ctrl+Neo+Neo** (Ctrl+Amiga+Amiga), **Ctrl+Alt+Del** i **Ctrl+Neo+Esc**. Kao izborni omaž, posle restarta u ICE Look-u početni ekran može da pita *F1 Sto · F2 Neo DOS*, po QL-ovom pitanju F1 i F2 pri paljenju (1984); podrazumevano isključeno, najviše 3 sekunde.

Bez novog programa: izbor je deo starta, izgled je deo stola. Oko 1,5 č-m za oba koraka. Mala slika za preview dolazi sa korakom 149; HTML demo i video tek na prekretnici.

Inspirisano: meni sesije u Linux menadžerima prijave (GDM i LightDM, 2000-te); Amiga Early Startup Control (Kickstart 2.0, 1990); Sinclair QL dugme za reset i pitanje F1/F2 pri paljenju (Sinclair Research, 1984); QL ICE (Eidersoft, 1985); prozori sa informacijom u QJump Pointer Environment-u (1986).
