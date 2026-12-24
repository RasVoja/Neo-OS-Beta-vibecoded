# Igre u 1.0, 1.3 i kasnije

[English](GAMES.md) · **Srpski** · Plan, 27. novembar 2026.

Vlasnik je tražio da se igre, i što više ranijih Pro mogućnosti, prebace u plan za obične računare. Pravilo: igra ulazi u plan ako radi u softveru na običnom x86_64 ili ARM hardveru. Svaka igra ispod radi u softveru na takvom hardveru. Gotove igre, Arkada i polica sa strategijama su **1.0**; naše Neo igre su **1.3** ([ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md)). Koliko dobro koja vrsta igara radi na Raspberry Pi 5, Intel Core 10. generacije i AMD Zen 2 računaru procenjeno je u [FEATURES.sr.md, odeljak 4](FEATURES.sr.md#4-performanse-na-današnjem-hardveru-procena).

Preuzeto sa strane Neo igre iz pregleda. „Originalno” znači originalna igra žanra; licencirane igre traže pisanu licencu nosioca prava pre isporuke.

## Naše Neo igre [1.0, 1.3]

| Igra | Žanr | Izvor | Verzija i plan |
| --- | --- | --- | --- |
| Velemajstor | Šah | Originalno, motor Stockfish (GPL) | **1.3.** Motor i tabla u Neo Kitu; 3D tabla samo ako radna površina ima 3D, inače ravna tabla |
| Pasijans i Minolovac | Paket klasika (Pasijans, Ćelije, Srca, Minolovac) | Originalno, žanr Windows klasika | **1.0, od prvog paljenja.** Najmanja i najjeftinija; prva igra koja se isporučuje |
| Kristal | Padajući blokovi, šestougaoni | Originalna pravila (Tetris je licenciran) | **Kasnije** (još bez koraka; režim Dragulji je 1.1, korak 801). Zvuk i čestice vezani za muziku iz Gramofona |
| Fliper Kosmos | Fliper | Originalno | **1.3.** Softverska fizika, više stolova |
| Šumski Bane | 2D platformer | Originalno | **1.3** (korak 930). Šarena 2D grafika |
| Blok 70 | Pucačina iz prvog lica | Originalno, Quake motor (GPL) | **1.3** (korak 962). Traži 3D u Linux boxu ili nativni renderer |
| Uskoci | Pomorska avantura, Jadran, 16. vek | Originalno | **1.3.** Najveća igra; početi od trgovine i plovidbe |
| Ponoćni poker | Karte, 18+ | Originalno | **1.3, samo odrasli profil.** Skriven na dečjim profilima ([KIDS.sr.md](KIDS.sr.md)); traži profil sa proverenim uzrastom |
| Školsko zvono | Školska avantura, pogled sa strane, u stilu ZX Spectruma | **Originalno**, omaž igri *Skool Daze* (Microsphere, 1984, ZX Spectrum) | **1.3.** Svoj đak u školi punoj nastavnika i drugara koji idu po rasporedu časova; umesto praćke, pobeđuje se odgovorima na pitanja iz Neo Škole (matematika, jezici, istorija) i pomaganjem drugarima. Izgled Spectruma (8 boja, „sudar atributa” kao filter po želji), zvuk u stilu Spectrum zvučnika. Namerno edukativna: pitanja dolaze iz paketa Neo Škole, nastavnici mogu dodati svoja |
| Warblade Neo | Pucačina | **Licencirano**, nosilac prava imenovan u specifikaciji | **Ne dok licenca ne postoji.** Original je radio u 68030 jezgru; softverski remake je moguć kad se licenca dobije |

## Šta je izloga značila i šta se menja

U specifikaciji je svaka igra i „pokazivala deo hardvera”. Na običnim računarima svaka igra radi u softveru ili na grafičkoj kartici samog računara, pa se red „Pokazuje: …” izbacuje iz ovih dokumenata (vidi napomenu na kraju).

## Gotove igre za 1.0 [1.0]

Dodato 27. novembra 2026. Ove igre već postoje kao slobodan softver za x86_64 i ARM Linux, pa ne čekaju ni Neo igre ni Neo hardver. Rade u **Linux kutiji** preko **Flatpaka** (Flathub), pojavljuju se na polici sa igrama pod jednostavnim imenom i sa redom „zasnovano na” ([APP-NAMES.sr.md](APP-NAMES.sr.md)) i dobijaju samo ono što Brava dozvoli: svoj folder za snimljene pozicije, zvuk, a mrežu samo kad igri treba. 3D igre koriste Mesu (na starim PC-jima njen softverski renderer, sporije, ali radi).

| Prikazuje se kao | Zasnovano na | Žanr | Licenca (proveriti ponovo) | Napomene |
| --- | --- | --- | --- | --- |
| Karting | SuperTuxKart | Trke kartinga | GPL-3.0 | 3D; podeljen ekran i igra preko mreže |
| Carstva | 0 A.D. | Istorijska strategija u realnom vremenu | GPL-2.0+ za kod, CC BY-SA za crteže | 3D; traži više memorije, profili za odrasle i tinejdžere |
| Kocke | Luanti (ranije Minetest) | Gradnja sveta od kocki | LGPL-2.1+ za kod, CC BY-SA za medije | Verzija za Dečju sobu sa zaključanom listom servera ([KIDS.sr.md](KIDS.sr.md)) |
| Mehurići | Frozen Bubble | Mozgalica | GPL-2.0 | 2D, mala, dobra za prvo paljenje |
| Wesnoth | Battle for Wesnoth | Fantastična strategija na poteze | GPL-2.0+ | 2D; kampanje uče polako, pristaje nivou Mirno |

## Arkada i emulatori [1.0]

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

**Skin** menja samo kako Sala izgleda: boje, oblik pločica sa omotima, font naslova, male zvuke i kratak početak. Bira se **odvojeno od teme sistema**: sto u Neo Srebru može da otvori Salu u Zlatnom ormariću. Sve ovde je **[1.0]**.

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

Konzolne igre poznaje ceo sistem, ne samo Arkada. Sve ovde je **[1.0]**, na običnim x86_64 i ARM računarima.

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

Preuzimanje fajlova igara i muzike preko **qBittorrenta** je takođe program iz 1.0; vidi [MUSIC.sr.md](MUSIC.sr.md) (M2).

## Potjera: borbena vožnja za punu verziju (dodato 29. novembra 2026)

| Igra | Žanr | Izvor | Plan |
| --- | --- | --- | --- |
| **Potjera** (radni naslov) | Borbena vožnja: juri i zaustavi automobile u bekstvu na autoputevima, kroz gradove i planinske prevoje, sa turbom, rampama i partnerom na radiju | **Originalno**: sopstveni automobili, putevi, likovi i muzika; omaž žanru, ne kopija neke igre | **Puna verzija, kasnije** (posle Bloka 70). Softverski 3D kroz 3D u Neo Kitu ili Linux kutiju; režim pikselske umetnosti sa skaliranjem sprajtova za starije računare; podeljen ekran za dva igrača; Dečja soba dobija verziju bez oružja, samo sustizanje i „tapka” |

**Inspirisano (platforma, godina):** serijal Chase H.Q. (Taito, arkada, 1988; nastavci iz 1992. kao *Super Chase: Criminal Termination* i *Super H.Q.*, detalje treba proveriti) za potjeru i partnera na radiju; Road Blasters (Atari Games, arkada, 1987) za vožnju sa gorivom i dodacima. Sva imena i crteži su Neo. Oko **14 čovek-meseci** (igra, računa se odvojeno od koraka sistema); dolazi u **koraku 4** redosleda ispod, posle Bloka 70.

## Bolja strategija: OpenXcom i slobodne strateške igre (dodato 30. novembra 2026)

Vlasnik je pitao da li slobodne igre koje Neo daje mogu da dobiju dublju strategiju i da li **OpenXcom** može da dođe sa data fajlovima. Kratak odgovor: **OpenXcom je slobodan (GPL-3.0) i Neo može da ga isporuči, ali data fajlovi originalnog X-COM-a nisu slobodni i Neo ne sme da ih isporuči; korisnik ih donosi iz svoje kopije (Steam ili GOG), a Neo pored njega isporučuje potpuno slobodne strateške igre.**

### OpenXcom: šta je i šta traži

| | |
| --- | --- |
| Šta | Nova implementacija motora otvorenog koda za *UFO: Enemy Unknown* / *X-COM: UFO Defense* (MicroProse, 1994) i *X-COM: Terror from the Deep* (MicroProse, 1995): globus, gradnja baza, istraživanje i taktičke bitke na poteze |
| Licenca | **GPL-3.0** (kod); OpenXcom Extended (OXCE), fork koji koristi većina velikih modova, takođe GPL-3.0 |
| Data fajlovi | **Potrebni i nisu slobodni.** OpenXcom kaže da traži „čistu kopiju” originalne igre ([openxcom.org](https://openxcom.org/?p=916)). Grafika, zvuci, muzika i mape pripadaju vlasniku prava (danas Take-Two / 2K; treba proveriti). Igra se još prodaje (Steam, GOG), nije abandonware, i Neo **ne sme** da stavi fajlove u ISO, u Riznicu ili na mirror |
| Demo | Igrivi demo *UFO: Enemy Unknown* postojao je 1994. ([UFOpaedia, Demos](https://www.ufopaedia.org/index.php/Demos_(EU))); da li OpenXcom radi sa demo podacima i da li demo sme da se deli **treba proveriti**. Do tada: nema dema u paketu |
| Veličina i zahtevi | Mali: motor nekoliko MB, originalni podaci oko 30 MB (UFO) i 60 MB (TFTD); 2D, radi na Raspberry Pi 5 i na svakom Zen 2 ili Intel 10. generacije PC-ju; veliki OXCE modovi (The X-Com Files, Final Mod Pack) traže više memorije, ali i dalje malo. **[1.0] kandidat** |
| Veliki modovi | Većina velikih modova (The X-Com Files, Final Mod Pack, X-Piratez) i dalje **traži originalne podatke** ispod svoje grafike; licence se razlikuju od moda do moda, pa se svaki proverava pre nego što ga Riznica ponudi (treba proveriti) |
| Srodno | **OpenApoc** (GPL-3.0) radi isto za *X-COM: Apocalypse* (1997) i takođe traži podatke sa originalnog CD-a |

**U Neu:** OpenXcom dolazi kao gotova igra u Arkadi pod jednostavnim imenom **„Branioci”** (zasnovano na OpenXcom), samo motor, sa stranom *Donesi fajlove svoje igre* ispod. Na polici čeka sa sivom koricom i ikonom ključa dok podaci ne stignu.

### Arkada: „ova igra traži tvoje fajlove”

Arkada i Grunch/Obnova tretiraju svaku igru kojoj trebaju korisnikovi podaci na isti način, bilo da je OpenXcom, OpenApoc, Pyskool, MAME ROM ili BIOS konzole:

1. **Neo isporučuje samo slobodni motor.** Motor se gradi, potpisuje i drži svežim kroz Obnovu kao svaki emulator ([INSTALLER.sr.md](INSTALLER.sr.md)). Zaštićene fajlove Neo nikad ne isporučuje, ne preslikava i ne preuzima.
2. **Jasna strana u Arkadi:** *„Ovoj igri trebaju fajlovi iz tvoje kopije X-COM: UFO Defense (Steam, GOG ili originalni CD). Neo ne može da ti ih da.”* Sa tri dugmeta: **Nađi ih na ovom računaru** (gleda u uobičajene Steam i GOG foldere, i u Linux kutiji), **Izaberi folder ili CD/ISO**, **Gde mogu da je kupim?** (otvara stranu prodavnice u Pregledaču, bez partnerskih linkova).
3. **Provera, pa kopija.** Arkada proverava fajlove prema spisku imena i kontrolnih suma (kao što MAME proverava komplete ROM-ova), kopira ih u folder igre u `DOCS:Games/` (nikad u sistem) i jasno kaže šta nedostaje.
4. **Ažuriranja ne kvare.** Posle ažuriranja motora kroz Obnovu Arkada ponovo proverava fajlove; prethodna verzija motora ostaje za povratak jednim klikom.
5. **Rezerva zna.** DeLorean čuva tvoje sačuvane partije i, samo ako štikliraš, kopirane fajlove igre ([BACKUP.sr.md](BACKUP.sr.md)).

Inspirisano: podešavanje foldera sa podacima u OpenXcom-u (od 2010), provera kompleta ROM-ova u MAME-u (MAME, od 1997), OpenRA pomoćnik „instaliraj sadržaj sa originalnog diska ili besplatnog preuzimanja” (od 2010) i Debianov `game-data-packager` (2010-te, godinu treba proveriti).

### Potpuno slobodne strateške igre (bez spoljnih podataka)

Dolaze kao gotove igre preko Flatpaka, kao u tabeli gore. Sve licence **treba ponovo proveriti** pre izdanja.

| Prikazano kao | Zasnovano na | Žanr | Licenca (proveriti) | Veličina i verzija |
| --- | --- | --- | --- | --- |
| **Invazija** | UFO: Alien Invasion | U stilu X-COM-a: globus, baze, istraživanje, bitke odreda na poteze u 3D | GPL-2.0+ kod; podaci uglavnom GPL i CC BY-SA, u Debian main | ~1,5 GB, 3D; **[1.0]** na Zen 2 i Intel 10. gen., sporo na Pi 5. **Potpuno slobodan odgovor na X-COM**; poslednje izdanje 2.5 (2016), proveriti koliko je živ |
| **Galaksije** | FreeOrion | Svemirsko carstvo na poteze (4X) | GPL-2.0 kod, CC BY-SA 3.0 sadržaj | ~300 MB; **[1.0]**, i na Pi 5 |
| **Civilizacija** | Freeciv | Gradnja carstva na poteze | GPL-2.0+ | Mala, 2D; **[1.0]**, dobra prva strategija, i na Pi 5; igra preko veba i mreže |
| **Pruge** | OpenTTD sa OpenGFX, OpenSFX, OpenMSX | Prevoz i ekonomija | GPL-2.0 (motor i slobodni kompleti grafike, zvuka i muzike) | Mala, 2D; **[1.0]**, radi svuda. **Uzoran primer**: počeo je uz originalne podatke *Transport Tycoon Deluxe*, a sada dolazi sa svojim slobodnim kompletima |
| **Naseljenici** | Widelands | Ekonomija i gradnja | GPL-2.0+ | ~400 MB, 2D; **[1.0]** |
| **Carstva** | 0 A.D. | Istorijska strategija u realnom vremenu | GPL-2.0+ kod, CC BY-SA crteži | Već u tabeli gore |
| **Wesnoth** | Battle for Wesnoth | Fantastična strategija na poteze | GPL-2.0+ | Već u tabeli gore |
| **Warzone** | Warzone 2100 | Strategija u realnom vremenu, bliska budućnost | GPL-2.0+ (oslobodili Pumpkin Studios / Eidos 2004) | ~500 MB, 3D; **[1.0]** na Zen 2 i Intel 10. gen. |
| **Tenkovi i crvi** | Hedgewars | Artiljerija na poteze, smešna | GPL-2.0 kod, mešoviti slobodni crteži | Mala; **[1.0]**, porodična igra |
| **Komanda** | OpenRA | Klasična strategija u realnom vremenu | GPL-3.0 motor | Traži originalne podatke *Command & Conquer* / *Red Alert*, koje je EA objavio kao **freeware** (2007/2008); OpenRA-in pomoćnik ih sam preuzima, pa Arkada samo upućuje na njega. Da li Neo sme da ih preslika **treba proveriti**; do tada ne |

**Preporuka za policu strategija, redom:** prvo Freeciv i OpenTTD (najmanji, rade na Pi 5), pa UFO: Alien Invasion kao slobodni X-COM, FreeOrion i Widelands, pa OpenXcom („Branioci”) sa *Donesi fajlove svoje igre* za one koji imaju X-COM.

### Neo koncept igre sa LTDFM muzikom (opcioni, odvojeni paket)

Vlasnikov izdavač **LTDFM** (LTDFM Music Global) može da dozvoli korišćenje svoje muzike i omota u Neo igrama. Ovo je **plan, ne obećanje**, i zavisi od pisanog dogovora.

- **Odvojen paket, ne u slobodnom ISO-u.** Muzika i crteži pod licencom izdavača **nisu slobodni (nisu GPL ni CC)**, pa dolaze kao poseban opcioni paket, npr. *Neo Soundtrack paket: LTDFM*, koji korisnik namerno instalira. GPL igre i ISO ostaju potpuno slobodni; igre se igraju i bez paketa, sa slobodnom muzikom.
- **Šta dogovor mora da kaže (proveriti sa izdavačem):** koje numere i slike; smeju li da se **besplatno dele** uz igre; na kojim mestima (dodatak uz ISO, preuzimanje iz Riznice, videi, demoi); tekst zahvalnice; koliko dugo; smeju li u videe i demoe; kako stoje prava izvođača i kolektivne organizacije (npr. SOKOJ u Srbiji; proveriti).
- **Gde se uklapa:** prvo naše Neo igre: **Kristal** (zvuk i čestice već prate muziku), **Fliper Kosmos** (jedan sto po albumu), **Potjera** (radio u kolima), **Šumski Bane**, početak i attract mode Arkadne sale, plus *Gramofon* plejliste za igre. Crteži (omoti, posteri) mogu da postanu sto flipera, pozadine Kristala ili ekran za učitavanje, uvek sa imenom autora.
- **Zahvalnica u igri.** Svaka numera pokazuje *izvođač, naslov, LTDFM* na strani muzike u igri i na odjavnoj špici.

Inspirisano: muzika za igre licencirana od izdavača, npr. *Wipeout* (Psygnosis, PlayStation, 1995) i *Tony Hawk's Pro Skater* (Neversoft, 1999); pravilo slobodnih igara da neslobodan sadržaj ide u odvojen paket (Debian main i non-free, 1990-te).

Koraci kodiranja 560 do 565, oko 5 čovek-meseci ([PROGRESS.md](PROGRESS.md)). Demo strana i video su planirani za milestone (bez renderovanja sada).

### Verzija 1.1: igre domaće u Neou (dodato 3. decembra 2026)

**Da li igre treba prilagođavati?** Za 1.0 ne: svaka igra iz Open Games Pack-a već postoji na Flathubu za x86_64 (većina i za ARM) i radi bez promena u Linux kutiji. Neo dodaje samo svoj sloj oko njih: ime na polici sa redom „zasnovano na”, stranu pomoći „Kako se igra”, dozvole kroz Lock (svoj folder za sejvove, zvuk, mreža samo kad treba), mapiranje džojpeda i režim za kauč u Arkadnoj sali, i stranu *Donesi fajlove svoje igre* za OpenXcom i OpenRA. 2D igre (Freeciv, OpenTTD, Widelands, Wesnoth) odmah rade dobro; 3D igre (UFO: Alien Invasion, Warzone 2100, 0 A.D.) traže grafičku karticu u Linux kutiji, do tada softversko crtanje, sporo.

**Verzija 1.1** ih čini domaćim, bez Linux kutije, koraci 566 do 571, oko 24 čovek-meseca:

| Korak | Šta |
| --- | --- |
| 566 | Neo pozadina za SDL2 i SDL3 na Neo Kitu (prozor, tasteri, miš, džojped, zvuk): većina otvorenih igara koristi SDL, pa se prevode bez promene svog koda |
| 567 | OpenGL i Vulkan za domaće igre kroz Neo RTG (OpenGL preko Zinka); softversko crtanje kao rezerva |
| 568 | Prvi domaći 2D portovi: Freeciv, OpenTTD, Battle for Wesnoth, Widelands, Hedgewars, Frozen Bubble |
| 569 | Domaći 3D portovi: UFO: Alien Invasion, Warzone 2100, SuperTuxKart, 0 A.D., FreeOrion |
| 570 | OpenXcom i OpenRA domaći sa *Donesi fajlove svoje igre*; ARM verzije podešene za Raspberry Pi 5 (netestirano dok se ne javi neko ko testira na ARM-u) |
| 571 | Neo dodir u svakoj igri: Neo Kit dijalozi za fajlove, taster za zamrzavanje, sejvovi u `DOCS:Games/` za DeLorean, srpski prevodi provereni i poslati uzvodno, „Kako se igra”, pločica u Arkadnoj sali |

Male Neo zakrpe nudimo uzvodno gde ih projekti prihvate, da bi portovi ostali laki za ažuriranje kroz Obnovu.

Inspirisano: SDL portovi za AmigaOS 4 i MorphOS (2000-te), domaći portovi igara za Haiku kroz HaikuPorts (2010-te), domaći Linux portovi na Steamu (Valve, 2013).

## Redosled

1. Gotove igre i Arkada preko Flatpaka, čim Linux kutija proradi (traže Linux kutiju, zvuk i policu sa igrama).
2. Pasijans i Minolovac (traže Neo Kit i radnu površinu).
3. Velemajstor, Kristal, Fliper Kosmos, Šumski Bane.
4. Blok 70, Uskoci, Ponoćni poker, pa Potjera.
5. Warblade Neo samo uz licencu.
6. Polica strategija: Freeciv i OpenTTD, pa UFO: Alien Invasion, FreeOrion i Widelands, pa OpenXcom („Branioci”) sa *Donesi fajlove svoje igre*; LTDFM paket muzike tek posle pisanog dogovora.
7. Verzija 1.1: domaći Neo portovi Open Games Pack-a (koraci 566 do 571).
8. Verzija 1.3: Neo igre napravljene u Neo BASIC-u i Rust-u (Dijanin trag, Šumski Bane, Sputnik 89, koraci 924 do 940), demoi motora koji rastu u igre i ostale igre iznad sa Orbitom i Arenom 22 u punoj verziji (koraci 941 do 949 i 960 do 971) ([ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md)).
9. Verzija 1.3, tema 4: Neo igre koriste ceo sistem (profil za igru, svoj ekran, sejv bilo gde, port po igri, datatype-ovi, Dijanini saveti, vidžeti, tvoja muzika, drugi monitor, LAN bez naloga, pravilo poštenih igara), koraci 1143 do 1158 ([GAMES-OS.sr.md](GAMES-OS.sr.md)).

Igre koriste ista pravila pomoći kao ostali programi ([HELP.sr.md](HELP.sr.md)): jednostavno ime, red „zasnovano na” i prva strana „Kako se igra”.

## Konceptni hardver (odvojeno)

> Na konceptnim računarima (Neo 500, 2000, 4000 i ručni NeoPocket; konceptni hardver, nije potreban) svaka igra bi pokazivala i neki Neo čip ili FPGA jezgro, a Arkada bi dobila FPGA jezgra. Ništa od toga nije potrebno za NBPOS; izdanje podešeno za taj hardver bilo bi samo optimizovana podverzija ([CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md)).

Koraci (23. decembar 2026): paket klasika (Pasijans, FreeCell, Srca, Minolovac) i osnovna igra Kristal su korak **1019** u 1.0; Warblade Neo je korak **1038**, 1.3, tek kad licenca postoji, [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md).
