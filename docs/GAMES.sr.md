# Igre u Lite-u

[English](GAMES.md) · **Srpski** · Plan, 27. novembar 2026.

Vlasnik je tražio da se igre, i što više ranijih Pro mogućnosti, prebace u **Lite** verziju. Pravilo: igra ulazi u Lite ako radi u softveru na običnom x86_64 ili ARM hardveru. Svaka igra ispod radi u softveru na takvom hardveru; koliko dobro koja vrsta igara radi na Raspberry Pi 5, Intel Core 10. generacije i AMD Zen 2 računaru procenjeno je u [FEATURES.sr.md, odeljak 4](FEATURES.sr.md#4-performanse-na-današnjem-hardveru-procena).

Preuzeto sa strane Neo igre iz pregleda. „Originalno” znači originalna igra žanra; licencirane igre traže pisanu licencu nosioca prava pre isporuke.

## Naše Neo igre [lite]

| Igra | Žanr | Izvor | Plan za Lite |
| --- | --- | --- | --- |
| Velemajstor | Šah | Originalno, motor Stockfish (GPL) | **Lite.** Motor i tabla u Neo Kitu; 3D tabla samo ako radna površina ima 3D, inače ravna tabla |
| Pasijans i Minolovac | Paket klasika (Pasijans, Ćelije, Srca, Minolovac) | Originalno, žanr Windows klasika | **Lite, od prvog paljenja.** Najmanja i najjeftinija; prva igra koja se isporučuje |
| Kristal | Padajući blokovi, šestougaoni | Originalna pravila (Tetris je licenciran) | **Lite.** Zvuk i čestice vezani za muziku iz Gramofona |
| Fliper Kosmos | Fliper | Originalno | **Lite.** Softverska fizika, više stolova |
| Šumski Bane | 2D platformer | Originalno | **Lite.** Šarena 2D grafika |
| Blok 70 | Pucačina iz prvog lica | Originalno, Quake motor (GPL) | **Lite, kasnije.** Traži 3D u Linux boxu ili nativni renderer |
| Uskoci | Pomorska avantura, Jadran, 16. vek | Originalno | **Lite, kasnije.** Najveća igra; početi od trgovine i plovidbe |
| Ponoćni poker | Karte, 18+ | Originalno | **Lite, samo odrasli profil.** Skriven na dečjim profilima ([KIDS.sr.md](KIDS.sr.md)); traži profil sa proverenim uzrastom |
| Školsko zvono | Školska avantura, pogled sa strane, u stilu ZX Spectruma | **Originalno**, omaž igri *Skool Daze* (Microsphere, 1984, ZX Spectrum) | **Lite.** Svoj đak u školi punoj nastavnika i drugara koji idu po rasporedu časova; umesto praćke, pobeđuje se odgovorima na pitanja iz Neo Škole (matematika, jezici, istorija) i pomaganjem drugarima. Izgled Spectruma (8 boja, „sudar atributa” kao filter po želji), zvuk u stilu Spectrum zvučnika. Namerno edukativna: pitanja dolaze iz paketa Neo Škole, nastavnici mogu dodati svoja |
| Warblade Neo | Pucačina | **Licencirano**, nosilac prava imenovan u specifikaciji | **Ne dok licenca ne postoji.** Original je radio u 68030 jezgru; softverski remake je moguć kad se licenca dobije |

## Šta je izloga značila i šta se menja

U specifikaciji je svaka igra i „pokazivala deo hardvera”. Na Lite-u svaka igra radi u softveru ili na grafičkoj kartici samog računara, pa se red „Pokazuje: …” izbacuje iz Lite dokumenata (vidi napomenu na kraju).

## Gotove igre za Lite [lite]

Dodato 27. novembra 2026. Ove igre već postoje kao slobodan softver za x86_64 i ARM Linux, pa ne čekaju ni Neo igre ni Neo hardver. Rade u **Linux kutiji** preko **Flatpaka** (Flathub), pojavljuju se na polici sa igrama pod jednostavnim imenom i sa redom „zasnovano na” ([APP-NAMES.sr.md](APP-NAMES.sr.md)) i dobijaju samo ono što Brava dozvoli: svoj folder za snimljene pozicije, zvuk, a mrežu samo kad igri treba. 3D igre koriste Mesu (na starim PC-jima njen softverski renderer, sporije, ali radi).

| Prikazuje se kao | Zasnovano na | Žanr | Licenca (proveriti ponovo) | Napomene |
| --- | --- | --- | --- | --- |
| Karting | SuperTuxKart | Trke kartinga | GPL-3.0 | 3D; podeljen ekran i igra preko mreže |
| Carstva | 0 A.D. | Istorijska strategija u realnom vremenu | GPL-2.0+ za kod, CC BY-SA za crteže | 3D; traži više memorije, profili za odrasle i tinejdžere |
| Kocke | Luanti (ranije Minetest) | Gradnja sveta od kocki | LGPL-2.1+ za kod, CC BY-SA za medije | Verzija za Dečju sobu sa zaključanom listom servera ([KIDS.sr.md](KIDS.sr.md)) |
| Mehurići | Frozen Bubble | Mozgalica | GPL-2.0 | 2D, mala, dobra za prvo paljenje |
| Wesnoth | Battle for Wesnoth | Fantastična strategija na poteze | GPL-2.0+ | 2D; kampanje uče polako, pristaje nivou Mirno |

## Arkada i emulatori [lite]

Arkada (emulatori i kutije) ih prvo pokreće preko Flatpaka, a kasnije izvorno. Korisnik donosi sopstvene ROM-ove, diskove i fajlove igara; Neo ne isporučuje nijedan.

| U Arkadi | Zasnovano na | Licenca (proveriti ponovo) | Za |
| --- | --- | --- | --- |
| DOS kutija | DOSBox (kandidat je DOSBox Staging) | GPL-2.0+ | Stare PC igre i programi iz DOS-a |
| Kutija za avanture | ScummVM | GPL-3.0+ | Avanture na klik; mnoge besplatne igre (Beneath a Steel Sky, Flight of the Amazon Queen) mogu se ponuditi iz Riznice |
| Arkadne mašine | MAME (Multiple Arcade Machine Emulator), prvo samostalni program, kasnije libretro jezgro | GPL-2.0+ u celini; mnogi izvorni fajlovi i BSD-3-Clause | Arkadne mašine na žeton i mnogi stari računari i konzole, na x86_64 i ARM-u (postoji na Flathubu). Korisnik donosi ROM-ove; nude se samo ROM-ovi čiji vlasnici dozvoljavaju slobodnu upotrebu (spisak na mamedev.org) |
| Retro kutija | RetroArch (libretro jezgra) | GPL-3.0; svako jezgro ima svoju licencu | Konzole i kućni računari; isporučuju se samo jezgra sa slobodnom licencom |
| Classic Mac | iz [SYSTEM7-REFERENCE.sr.md](SYSTEM7-REFERENCE.sr.md) | vidi tamo | Emulatori klasičnog Mac-a |
| Amiga | FS-UAE, iz [AMIGA.sr.md](AMIGA.sr.md) | GPL-2.0+ | Emulator Amige |
| ZX Spectrum | Fuse (Free Unix Spectrum Emulator), samostalno i kao libretro jezgro | GPL-2.0+ | Spectrum 48K, 128K i +3. Amstrad dozvoljava da se Spectrum ROM-ovi isporučuju uz emulatore, pa ova kutija radi od prvog paljenja; mnogi autori su svoje Spectrum igre pustili u slobodnu distribuciju |

### Arkadna sala: pokretač igara (dodato 29. novembra 2026)

Arkada dobija lice pred kojim vredi sesti: **Salu**, prikaz unutar Arkade, ne novi program. Otvara se kad se Arkada pokrene i radi isto mišem, tastaturom ili džojpedom.

- **Velike korice, kao kertridži u slotu.** Svaka igra je velika pločica sa koricom ili natpisom, imenom, godinom i kutijom u kojoj radi. Red pločica liči na slotove arkadnog ormana sa više igara; izabrana malo izađe napred.
- **Pokretna slika kad staneš na igru.** Pređi mišem ili pomeri fokus džojpedom i korica postane kratak nemi isečak igre (attract mode, ili snimak koji je korisnik napravio), sa zvukom tek posle trenutka i samo ako korisnik to želi. *Manje pokreta* pokazuje mirnu sliku.
- **Police.** Po žanru (tuče, pucačine, platforme, mozgalice, avanture, vožnja), po platformi (arkadne ploče, Amiga, ZX Spectrum, DOS, konzole, Classic Mac), po broju igrača, po deceniji; *Omiljene*, *Igrano skoro* i *Još neprobano*. Dečja soba vidi samo police koje roditelj dozvoli ([KIDS.sr.md](KIDS.sr.md)).
- **Brza pretraga.** Počni da kucaš bilo gde i Sala se sužava dok kucaš; na džojpedu točak sa slovima. `ARCADE "ime"` u Neo DOS-u odmah pokreće igru.
- **Režim za kauč.** Neo + Enter pravi Salu preko celog ekrana na 1920x1080 (ili u veličini monitora) sa krupnim slovima, za televizor preko sobe; profil monitora *Igre* može sam da je otvori ([MULTI-MONITOR.sr.md](MULTI-MONITOR.sr.md)).
- **Zna tvoje igre i bez interneta.** Sala čita imena, proizvođače, godine i broj igrača iz MAME-ovog spiska i iz otvorene libretro baze, a korice i isečke iz korisnikovih foldera; izvor slika na mreži je samo opcija koju korisnik uključi. Neo ne isporučuje ROM-ove, kao gore.
- **Motor se bira za tebe.** Sala pokreće svaku igru u pravoj kutiji (MAME, FinalBurn Neo, ScummVM, RetroArch, FS-UAE, Fuse; [MORE-IN-EACH.sr.md](MORE-IN-EACH.sr.md)), a taster za zamrzavanje, snimanje pozicija i lokalne tabele rekorda rade isto svuda.
- **Attract mode kao čuvar ekrana.** Kad računar miruje, Sala može da pušta isečke korisnikovih igara jedan za drugim (`BLANKER ARCADE`), pored čuvara iz Skrivene škrinje ([EASTER-EGGS.sr.md](EASTER-EGGS.sr.md)).
- **Svoj početak.** Kratak originalan početak: platinasta Boing loptica se dokotrlja i Dijana razvuče zavesu. Ne koristi se logo ni zvuk nijedne konzole.

**Inspirisano (platforma, godina):** izbor igara na Neo Geo MVS ormanu i konzola Neo Geo AES (SNK, 1990); početni ekran 3DO Interactive Multiplayer-a (The 3DO Company, 1993); početni ekran Amige CD32 (Commodore, 1993); MAME pokretači kao EmulationStation (2012) i Attract-Mode (2013); Steam Big Picture (Valve, 2012) za režim za kauč. Imena, slike i zvuci u Sali su Neo-ovi.

**Sveži emulatori, na Grunch način.** Emulatori Arkade stižu kroz Obnovu ([INSTALLER.sr.md](INSTALLER.sr.md)): servis za gradnju prati izdanja uzvodno (MAME izlazi otprilike jednom mesečno), gradi svako sa malim Neo zakrpama (Neo Kit prozor, taster za zamrzavanje, AutoTune verzije po nivou procesora), pušta probne igre, potpisuje ga i nudi kao jedan red u *Šta je novo*. Ovo je automatski do testova; izdanje čiji testovi padnu čeka čoveka. Pošto se MAME-ovi kompleti ROM-ova menjaju između verzija, Sala posle ažuriranja proveri korisnikove komplete i jasno kaže kojim igrama treba noviji komplet, a prethodna verzija emulatora ostaje instalirana za povratak jednim klikom. Korisnik bira *Stabilno* (podrazumevano) ili *Najnovije*. Inspirisano: Grunch (MorphOS, oko 2012).

Koraci kodiranja 292 do 297, oko 8 čovek-meseci ([PROGRESS.md](PROGRESS.md)). Demo stranica i video su planirani za kad Sala proradi (render na prekretnici).

### Konzolni skinovi za Arkadnu salu (dodato 29. novembra 2026)

**Zašto** (Vojin, 29. novembar 2026): „Da, daj i tu vrstu poštovanja i podrške za konzole i u glavnom OS-u i poseban skin uticaj na izgled Arkade (uključuje i NeoGeo ali i CDTV-CD32).”

**Skin** menja samo kako Sala izgleda: boje, oblik pločica sa omotima, font naslova, male zvuke i kratak početak. Bira se **odvojeno od teme sistema**: sto u Neo Srebru može da otvori Salu u Zlatnom ormariću. Sve ovde je **[lite]**.

| Skin | Kako Sala izgleda | Inspirisano (platforma, godina) |
| --- | --- | --- |
| **Platina** (podrazumevani) | Srebrno i belo, platinasta Boing loptica i Dijana | Neo-ov sopstveni |
| **Zlatni ormarić** | Crno i zlatno, pločice sa omotima kao slotovi ormarića sa više igara, krupan podebljan font naslova, isto kao tema (G1 do G5, [THEMES.sr.md](THEMES.sr.md)) | Izbor igre na Neo Geo MVS-u i Neo Geo AES (SNK, 1990) |
| **Srebrni daljinski** | Crno i srebrno, krupne mirne pločice čitljive sa kauča, svaka radnja na tasterima daljinskog (strelice, OK, nazad) | Amiga CDTV (Commodore, 1991) |
| **Plavi disk** | Duboka plava, disk koji se zavrti kad igra krene, saveti u četiri boje dugmadi sa kontrolera | Amiga CD32 (Commodore, 1993) |
| **Lila kontroler** | Lila i svetlosiva, okrugle pločice, L i R prelaze između polica | Super Famicom i Super Nintendo (Nintendo, 1990. i 1991) |
| **Turbo crna** | Crno sa crvenim (8 bita) ili plavim (16 bita) akcentom, oštre pločice koje brzo uklizavaju | Sega Master System (1985/1986) i Mega Drive / Genesis (Sega, 1988/1989) |
| **Noćna mačka** | Crno i crveno-narandžasto, teške ivice, maska tastature pokazuje police 1 do 9 i pretragu na 0 | Atari Jaguar (Atari Corp., 1993) |

- **Gde se menja:** u Arkadi, *Sala › Skin*, ili `ARCADE SKIN "Plavi disk"` u Neo DOS-u. Tema sistema ostaje gde je i bila, u *Podešavanja › Izgled*.
- **Prati policu** (izborno, podrazumevano isključeno): skin se sam menja sa policom koju otvoriš: polica Neo Geo u Zlatnom ormariću, polica CD32 u Plavom disku, polica CDTV u Srebrnom daljinskom i tako dalje. *Smanjeno kretanje* pretvara promenu u obično pretapanje.
- **Skin je fajl**, kao tema: može da se deli, a korisnikov sopstveni skin prolazi istu proveru kontrasta i brendova kao tema ([LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), *Poštovanje konzolnih brendova*).
- **Isti početak u svakom skinu:** platinasta Boing loptica se dokotrlja, a Dijana povuče zavesu, u bojama skina. Nikad se ne koristi logotip, zvuk pokretanja ni džingl neke konzole.
- **Slaže se sa Neo CD plejerom:** skinovi CDTV i CD32 dele palete sa skinovima režima Disk u Gramofonu ([MUSIC.sr.md](MUSIC.sr.md), M7), pa disk i igra izgledaju kao jedna porodica.

Inspirisano (platforma, godina): sistemske teme EmulationStation-a (2012); izbor igre na Neo Geo MVS-u (SNK, 1990); početni ekrani Amige CDTV (1991) i CD32 (1993) (Commodore). Imena, slike i zvuci svakog skina su Neo-ovi.

### Konzole u celom sistemu (dodato 29. novembra 2026)

Konzolne igre poznaje ceo sistem, ne samo Arkada. Sve ovde je **[lite]**, na običnim x86_64 i ARM računarima.

- **Prepoznaju se po sadržaju.** Datatipovi ([NETWORK-DATA.sr.md](NETWORK-DATA.sr.md)) prepoznaju konzolne fajlove po onome što je u njima, ne po imenu: kertridže za Super Nintendo (`.sfc`, `.smc`), Mega Drive i Master System (`.md`, `.gen`, `.sms`), Neo Geo setove (provereno prema MAME-ovoj listi), Jaguar kertridže (`.j64`, `.jag`), slike diskova za CD32 i CDTV (`.iso`, `.cue`, `.chd`). Otvorena libretro baza daje ime igre po kontrolnom zbiru, bez interneta.
- **Iz Ormara pravo u igru.** Dvostruki klik na konzolnu igru otvara je u Arkadi u pravom motoru; meni desnog klika ima *Igraj u Arkadi* i *Dodaj na policu*. Ormar pokazuje omot umesto obične ikone fajla kad ga korisnik ima.
- **Motor po konzoli** (licence za ponovnu proveru; isporučuju se samo motori sa slobodnom licencom, ostali su izborno preuzimanje iz Riznice sa prikazanom licencom, kao za FinalBurn Neo u [MORE-IN-EACH.sr.md](MORE-IN-EACH.sr.md), E2):

| Konzola | Isporučen motor | Izborni motor | Napomena |
| --- | --- | --- | --- |
| Neo Geo MVS, AES i CD | MAME (GPL-2.0+) | FinalBurn Neo (nekomercijalna licenca) | Korisnik donosi BIOS i setove igara |
| Super Nintendo / Super Famicom | bsnes (GPL-3.0) | Snes9x (nekomercijalna licenca) | bsnes je tačniji |
| Sega Master System | Gearsystem (GPL-3.0) | Genesis Plus GX (nekomercijalna licenca) | |
| Sega Mega Drive / Genesis | BlastEm (GPL-3.0) | Genesis Plus GX (nekomercijalna licenca) | Mega-CD samo sa izbornim motorom |
| Atari Jaguar | Virtual Jaguar (GPL-3.0) | | Ne radi svaka igra; Sala to jasno kaže |
| Amiga CDTV i CD32 | FS-UAE (GPL-2.0+, [AMIGA.sr.md](AMIGA.sr.md)) | | Traži korisnikov Kickstart i prošireni ROM (na primer iz Amiga Forever); AROS ROM kao slobodna zamena za neke naslove (za proveru) |

- **BIOS i firmver.** Neo ne isporučuje nijedan. Arkada proverava fajlove koje korisnik donese po kontrolnom zbiru, običnim rečima kaže koji nedostaje i gde ide, i nikad ga ne preuzima sa nezvaničnog izvora.
- **Kontroleri u rasporedu konzole.** Profili za raspored Super Nintenda, Sega kontrolere sa tri i šest dugmadi, Jaguar tastaturu, CD32 kontroler i CDTV daljinski biraju se sami za USB i Bluetooth kontrolere (i originalne kontrolere preko adaptera). Mapa se pokazuje kao crtež kontrolera i menja se u *Podešavanja › Kontroleri za igre*.
- **Polica Konzole** u Sali, sa policom za svaku konzolu; Dečja soba vidi samo police koje roditelj dozvoli ([KIDS.sr.md](KIDS.sr.md)).
- **Gde se šta menja:** izgled sistema u *Podešavanja › Izgled*; izgled Sale u *Arkada › Sala › Skin*; kontroleri u *Podešavanja › Kontroleri za igre*; motori i folderi za BIOS u *Arkada › Konzole*.

Inspirisano (platforma, godina): datatipovi (AmigaOS 3.0, Commodore, 1992); RetroArch plejliste i libretro baza (od 2010); EmulationStation (2012). Koraci kodiranja 379 i 380, sa izgledima u koracima 376 do 378 i 381 ([THEMES.sr.md](THEMES.sr.md)). PlayStation skin ni podrška nisu planirani (Vojin, 29. novembar 2026). Strana Sale sa biračem skinova i video su planirani za prekretnicu kad Sala proradi.

### Nasleđe ZX Spectruma

Arkada (MAME i retro kutije) je delom omaž kućnim računarima osamdesetih, a najviše **ZX Spectrumu**: u Jugoslaviji i širom Evrope bio je prvi računar cele jedne generacije, često domaći klon, sa igrama koje su se učitavale sa kasete. *Skool Daze* (1984) i nastavak *Back to Skool* (1985), autora Dejvida Rejdija i Kita Voringtona, klasičan su primer: škola koja živi po rasporedu časova, sa nastavnicima koji imaju imena i navike.

- **Školsko zvono** gore je Neo originalna igra u tom žanru, ne kopija: svoja škola, svoji likovi, svoja pravila.
- **Pyskool** Ričarda Dajmonda (GPL-3.0) je remake igara *Skool Daze* i *Back to Skool* otvorenog koda, u Pythonu. Koliko znamo, grafiku i zvuk pravi iz originalnih fajlova igre, koji nisu slobodni, pa Neo može ponuditi Pyskool u Riznici, a fajlove igre donosi korisnik, kao i svaki ROM. Njegov **SkoolKit** (GPL-3.0), alat za rastavljanje Spectrum igara, dobar je alat za kurs Neo Škole o tome kako rade stare igre.
- Spectrum kutija (Fuse) može pokrenuti originalni *Skool Daze* kad korisnik ima primerak.

Programi pod GPL-2.0-only ili drugim licencama idu kao posebni programi, nikad spojeni sa sistemom (pravilo u [AMIGA.sr.md](AMIGA.sr.md)).

Preuzimanje fajlova igara i muzike preko **qBittorrenta** je takođe Lite program; vidi [MUSIC.sr.md](MUSIC.sr.md) (M2).

## Potjera: borbena vožnja za punu verziju (dodato 29. novembra 2026)

| Igra | Žanr | Izvor | Plan |
| --- | --- | --- | --- |
| **Potjera** (radni naslov) | Borbena vožnja: juri i zaustavi automobile u bekstvu na autoputevima, kroz gradove i planinske prevoje, sa turbom, rampama i partnerom na radiju | **Originalno**: sopstveni automobili, putevi, likovi i muzika; omaž žanru, ne kopija neke igre | **Puna verzija, kasnije** (posle Bloka 70). Softverski 3D kroz 3D u Neo Kitu ili Linux kutiju; režim pikselske umetnosti sa skaliranjem sprajtova za starije računare; podeljen ekran za dva igrača; Dečja soba dobija verziju bez oružja, samo sustizanje i „tapka” |

**Inspirisano (platforma, godina):** serijal Chase H.Q. (Taito, arkada, 1988; nastavci iz 1992. kao *Super Chase: Criminal Termination* i *Super H.Q.*, detalje treba proveriti) za potjeru i partnera na radiju; Road Blasters (Atari Games, arkada, 1987) za vožnju sa gorivom i dodacima. Sva imena i crteži su Neo. Oko **14 čovek-meseci** (igra, računa se odvojeno od koraka sistema); dolazi u **koraku 4** redosleda ispod, posle Bloka 70.

## Redosled

1. Gotove igre i Arkada preko Flatpaka, čim Linux kutija proradi (traže Linux kutiju, zvuk i policu sa igrama).
2. Pasijans i Minolovac (traže Neo Kit i radnu površinu).
3. Velemajstor, Kristal, Fliper Kosmos, Šumski Bane.
4. Blok 70, Uskoci, Ponoćni poker, pa Potjera.
5. Warblade Neo samo uz licencu.

Igre koriste ista pravila pomoći kao ostali programi ([HELP.sr.md](HELP.sr.md)): jednostavno ime, red „zasnovano na” i prva strana „Kako se igra”.

## Konceptni hardver (odvojeno)

> Na konceptnim računarima (Neo 500, 2000, 4000 i ručni NeoPocket; konceptni hardver, nije potreban) svaka igra bi pokazivala i neki Neo čip ili FPGA jezgro, a Arkada bi dobila FPGA jezgra. Ništa od toga nije potrebno za Lite ([CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md)).
