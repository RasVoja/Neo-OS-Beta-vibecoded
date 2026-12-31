# Grafika: Neo RTG, jedan sloj iznad svake grafičke kartice

[English](GRAPHICS.md) · **Srpski** · Plan, 29. novembar 2026.

> **Prilagođava se mogućnostima kartice i uvek daje najbolju, najsvetliju i najoštriju sliku.**

**Gde smo danas:** Sto se crta na okvirnom baferu koji postavi pokretač sistema (UEFI GOP ili VBE), sa write-combining upisom, bez ubrzanja i bez nativnog grafičkog drajvera ([TEST-MACHINES.sr.md](TEST-MACHINES.sr.md), [REAL-PC-TEST.sr.md](REAL-PC-TEST.sr.md)). ISO traži 1920 x 1080 sa 32 bita. Ova strana planira šta sledi. Sve ovde je **[1.0]**: samo softver, na običnim x86_64 i ARM računarima, Neo hardver nije potreban.

## Ideja, po uzoru na Amiga RTG

Na Amigi je grafička kartica bilo kog proizvođača radila sa svakim programom zahvaljujući **RTG-u** (ReTargetable Graphics): CyberGraphX i Picasso96 stavili su jedan sloj između programa i kartice. Mali drajver kartice samo je govorio šta kartica ume (režimi, dubine boja, bliter), a sloj je radio ostalo. Program je tražio „ekran 1024 x 768 sa 16 bita“, nikad registar.

**Neo RTG** radi isto na današnjim računarima:

| # | Deo | Šta radi |
|---|---|---|
| G1 | **Karton kartice** | Pri pokretanju Neo RTG čita jedan **zapis mogućnosti** svake grafičke kartice i monitora: Vulkan osobine i granice uređaja, memoriju, izlaze, EDID monitora (rezolucije, osvežavanja, HDR i dubina boje) i GOP režime pokretača kao sigurnu osnovu. Svaki program i svako podešavanje čita taj jedan zapis; ništa se ne pogađa. |
| G2 | **Jedan API za programe** | Neo Kit i neo-gfx crtaju 2D isto na svakoj kartici (kao danas). 3D i računanje idu kroz **Vulkan 1.4**; OpenGL programi rade kroz **Zink** (OpenGL preko Vulkana); Direct3D u Linux kutiji kroz **DXVK** i **VKD3D-Proton**. Programi nikad ne pričaju sa drajverom proizvođača. |
| G3 | **Lak nativni drajver za prikaz** | Mali drajver u Tvrđavi **samo za izlaz slike**: postavi režim, menja stranice bez cepanja slike, hardverski kursor, više izlaza. To je mnogo manje od punog GPU drajvera i počinje od Intel Xe izlaza (Arc B580, test mašina). 3D i dalje dolazi od punog drajvera u Linux domenu drajvera (Mesa ANV, RADV, NVK ili NVIDIA drajver), pa Tvrđavi za svakodnevni Sto treba manje Linux delova, a za mirnu sliku nijedan. |
| G4 | **Režimi, rezervne rezolucije i osvežavanje** | Tri rezervne rezolucije koje svaka kartica mora da ponudi: **800 x 600**, **1024 x 768** i **1920 x 1080** (podrazumevana na test mašini sa Arc B580). Iznad toga, sopstvena nativna rezolucija monitora. Pravilo: **nativna rezolucija na najvišem osvežavanju koje kartica i monitor dele**, u duhu Amiginih režima **Productivity** i **DblPAL**, koji su istu sliku činili oštrom i mirnom na višoj frekvenciji. Režimi se zovu jasno: *1920 x 1080, 144 Hz (Productivity)*. |
| G5 | **Profili sami ograničavaju opcije** | Profili prikaza **Efficient**, **Pro** i **HDR** iz specifikacije. Neo RTG zasivi ono što kartica ili monitor ne mogu, sa razlogom u jednoj rečenici (*HDR: ovaj monitor ne prijavljuje HDR*). **Dubina boje** bira se kao Amigini **bitplanovi**: 8, 16, 24 ili 30 bita po pikselu, koliko kartica, monitor i profil dozvole. Efficient ograničava osvežavanje i efekte da štedi struju; Pro uzima najviše osvežavanje i pune boje; HDR dodaje 10-bitni izlaz i širok prostor boja samo gde ga podržavaju obe strane. |
| G6 | **Svetlije i oštrije od starta** | Celobrojno uvećanje za niske rezolucije (oštri pikseli, bez mutnoće), crtanje fontova prema stvarnoj gustini piksela, pun RGB opseg monitora (bez isprane slike sa ograničenim opsegom na HDMI-ju) i slika za kalibraciju u Podešavanja › Ekran. Korisnik uvek može da promeni, profil samo bira početak. |

**Inspirisano (platforma, godina):** CyberGraphX (Vision Factory Development, AmigaOS, 1995) i Picasso96 (Alexander Kneer i Tobias Abt, AmigaOS, 1996), dva Amiga RTG sistema; Amigin **ECS Productivity režim** (Commodore, 1990) i **AGA čipset** sa DblPAL-om i do 8 bitplanova (Commodore, A1200 i A4000, 1992); BeOS model grafičkih dodataka (Be Inc., od 1995), gde mali „accelerant“ drajver služi jednom app_serveru. Današnji uzor: Mesa Zink (od 2018) i Linux KMS API za prikaz.

## Neo for Retro PC: grafička strana

Starije kartice služi isti sloj, kroz **put kompatibilnosti**: OpenGL 2.1 (i 1.2 za najjednostavnije programe) na starijim Mesa drajverima, za Intel GMA (klasa X3100 i novije), ATI Radeon X1000 i NVIDIA GeForce 6 i 7, i softversko crtanje (llvmpipe) kao poslednja rezerva. Na takvim karticama Sto radi bez efekata na 1024 x 768 ili 1920 x 1080, 24 bita, a Vulkan programi se ne nude. Procesorska strana je u [INSTALLER.sr.md](INSTALLER.sr.md), odeljak *Neo for Retro PC*.

**Najstarije kartice, otvoreno** (odgovor od 29. novembra 2026): NBPOS **nema posebnu podršku za 3dfx Voodoo kartice** (1996 do 2000), **AGP** ni običnu **PCI** grafiku, i nije planirana. Ono što svaka kartica dobija je **okvir iz pokretanja**: na BIOS računaru GRUB postavlja VESA (VBE) režim iz BIOS-a same kartice, na UEFI računaru uzima GOP režim. ISO traži 1920 x 1080; gde kartica ili monitor to ne nude, rezerve su **1024 x 768** i **800 x 600** (kako GRUB bira najbliži VBE režim na pravim starim karticama je za proveru). Na okviru Sto crta procesor, bez efekata. Pravi profil Neo RTG-a, sa ubrzanjem, uključuje se **samo tamo gde postoji drajver**: Mesa drajver u Linux domenu drajvera (OpenGL 2.1 na GeForce 6 i 7, Radeon X1000, GMA X3100 i novijim; Vulkan na novijim karticama) ili laki sopstveni drajver ekrana (G3). AGP GeForce 6 ili 7 ili Radeon X1000 u ranoj Athlon 64 ili Pentium 4 ploči služi se kao i njena PCI Express sestra, kroz isti Mesa drajver (za testiranje kad tester ima takvu). 3dfx-ov Glide živi samo kao retro režim u Arkadi, kroz Glide omotač na Vulkanu ili OpenGL-u, nikad kao drajver za Voodoo karticu. Procesorska strana i cela tabela minimum / preporučeno / cilj su u [INSTALLER.sr.md](INSTALLER.sr.md), odeljak *Najstariji x86-64 računar*.

## Grafika po nivou (Minimum, Optimalno, Maksimum)

- **Minimum:** OpenGL 2.1 (put kompatibilnosti iznad), efekti isključeni; bez drajvera, framebuffer pri paljenju.
- **Optimalno:** Vulkan 1.1 ili noviji, ili bar OpenGL 3.3; svi efekti stola na 1920×1080, 60 Hz.
- **Maksimum:** najnoviji Vulkan koji drajver nudi (danas Vulkan 1.4, *treba proveriti* za svaku karticu); referentna kartica Intel Arc B580, 12 GB.

Nivo se pronalazi pri svakom paljenju i sto se sam podešava prema njemu; detalji i ručni izbor su u [REQUIREMENTS.sr.md](REQUIREMENTS.sr.md).

## Demo i video

Planirano: `docs/html/sr/demo/neo-rtg.html` (EN: `neo-rtg.html`) koji pokazuje zapis mogućnosti tri kartice i kako se podešavanja ekrana menjaju sa svakim profilom; video od 0:40 snimljen iz njega, označen „plan, još nije kodirano“. Renderuje se na sledećoj prekretnici, ne sada.

## Koraci kodiranja i procena

Posle koraka 332:

| Korak | Posao |
| --- | --- |
| 333 | Karton kartice: jedan zapis mogućnosti iz GOP režima, EDID-a i (sa Linux domenom drajvera) Vulkan osobina uređaja; `GFX` u Neo DOS-u ga ispisuje |
| 334 | Režimi i rezerve: lista režima, 800 x 600, 1024 x 768, 1920 x 1080 uvek prisutni, nativna rezolucija na najvišem zajedničkom osvežavanju, Productivity nazivi; Podešavanja › Ekran |
| 335 | Profili Efficient, Pro i HDR koji ograničavaju osvežavanje, dubinu boje (8/16/24/30 bita), HDR i efekte po zapisu, sa razlogom za svaku zasivljenu opciju; celobrojno uvećanje i pun RGB opseg |
| 336 | Jedan API: Vulkan 1.4 kroz Linux domen drajvera, Zink za OpenGL, put kompatibilnosti OpenGL 2.1 i llvmpipe; zatim lak nativni drajver za Intel Xe izlaz (postavljanje režima, menjanje stranica, kursor) |

Oko **20 čovek-meseci**: karton kartice 2, režimi i Podešavanja 3, profili 3, API i put kompatibilnosti 4, nativni Xe drajver za prikaz 8 (Vulkan i 3D ostaju u Linux domenu drajvera). Nativni 3D drajver za bilo koju karticu **nije** u ovoj proceni.

## Konceptni hardver (odvojeno, nije potreban)

> **Konceptni hardver.** Grafički čip VSA-6000 u Neo 500, 2000 i 4000 bio bi samo još jedna kartica na kartonu, ništa više. Ništa od toga ne postoji i ništa gore ne zavisi od toga ([CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md)).

Vidi i [FEATURES.sr.md](FEATURES.sr.md), [MULTI-MONITOR.sr.md](MULTI-MONITOR.sr.md), [THEMES.sr.md](THEMES.sr.md), [FILESYSTEM.sr.md](FILESYSTEM.sr.md).

## Stanje, 10. decembar 2026

| Korak | Kodirano |
| --- | --- |
| 333 | `GFX` u Neo DOS-u: karta, režim ekrana, EDID monitora (sada QEMU; preko kabla uz sopstveni drajver), GPU klasa |
| 334 | `GFX MODES`: režimi monitora i tri rezervna; GRUB traži 1920 x 1080, pa 1024 x 768, 800 x 600 |
| 335 | `GFX PROFILE EFFICIENT|PRO|HDR`: svaka opcija *može* ili *sivo* sa razlogom |
| 336 | prvi deo: pipe-ovi Intel Xe ekrana pročitani (nikad upisani) na Arc karti |
| 1260 | prvi deo: `GFX FLIP GO`, proba smene dve slike bez cepanja na Arc B kartici (`neo-xe`) |
