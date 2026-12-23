# Sistemski zahtevi: Minimum, Optimalno, Maksimum

[English](REQUIREMENTS.md) · **Srpski** · Plan, 29. novembar 2026.

> **Leti na svakoj klasi.**

Neo Boing Platinum OS (NBPOS) Lite radi na običnim **x86_64** računarima i **ARM (AArch64)** pločama. Ne treba mu nikakav Neo hardver. Ova strana postavlja tri nivoa, **Minimum**, **Optimalno** i **Maksimum**, kaže šta svaki nivo daje i objašnjava kako sistem sam pronalazi svoj nivo i sam se podešava prema njemu.

**Stanje:** ovo su ciljevi za Lite 1.0, ne merenja. Današnji ISO crta sto na framebufferu boot loadera (UEFI GOP ili VBE), još nema drajver za grafičku karticu ni za zvuk ([STATUS.sr.md](STATUS.sr.md)). Stavke označene *(treba proveriti)* još nisu potvrđene.

## 1. Tri nivoa na x86_64

Svi brojevi niže su **procene** za Lite 1.0, ne merenja.

| | **Minimum** | **Optimalno** | **Maksimum** |
| --- | --- | --- | --- |
| **Procesor** | **AMD Athlon 64 X2** (2005) ili **Intel Core 2** (2006), dva jezgra, x86-64 sa SSE2/SSE3. Ovo je **apsolutni minimum**. | **AMD Zen 2** (Ryzen 3000, npr. Ryzen 5 3600) ili **Intel Core 10. generacije** (npr. i5-10400) | **AMD Threadripper klasa** (referenca: Threadripper PRO 3945WX, 12 jezgara / 24 niti) ili **vrhunski Intel Core 10. generacije** (Core i9-10900K, 10 jezgara, ili Core i9-10980XE iz linije Core X 10000, 18 jezgara) |
| **Memorija (procena)** | **4 GB** (DDR2): sto, Neo programi i jedan ili dva programa iz Linux kutije; sa 2 GB se samo pokreće sto sa stika | **16 GB** (DDR4): sve odjednom, Kdenlive 1080p–4K sa proxy fajlovima; 8 GB radi uz manje programa iz Linux kutije | **64 GB** (referenca, DDR4-3200); **128 GB ili više** za 4K/8K video, više Gostiju (virtuelnih mašina) i velike gradnje |
| **Najbrže skladište klase** | **SATA II SSD** (oko 250 MB/s) na AHCI, ili Ultra320 SCSI / SAS 3 Gb/s na radnim stanicama; IDE/PATA UDMA/133 hard disk radi, sporo | **NVMe PCIe 4.0 SSD** (oko 5–7 GB/s) na Zen 2 X570/B550; na Intel pločama 10. gen. **NVMe PCIe 3.0** (oko 3,5 GB/s), jer te ploče nemaju PCIe 4.0 | **NVMe PCIe 4.0** na WRX80/TRX40 (referenca), više diskova u nizu (oko 20 GB/s i više); PCIe 5.0 diskovi na novijim pločama tu rade kao PCIe 4.0 |
| **Grafika** | **OpenGL 2.1** preko Mese, na PCIe karticama kao što su GeForce 6/7, Radeon X1000 ili Intel GMA X3100 (bez drajvera: framebuffer pri paljenju, VBE ili GOP; sto radi, efekti isključeni) | **Vulkan 1.1 ili noviji**, ili bar **OpenGL 3.3** gde Vulkana nema | **Najnoviji Vulkan koji drajver nudi** (danas Vulkan 1.4, *treba proveriti* za svaku karticu); referenca: **Intel Arc B580**, 12 GB |
| **Zvuk** | **Nivo Sound Blaster 16:** 16-bitni stereo PCM, 44,1 kHz, MIDI preko softverskog sintisajzera sa malim SoundFontom | **Nivo Sound Blaster AWE32 i noviji:** wavetable MIDI sa SoundFontovima, 32 glasa ili više, reverb i chorus | **Nivo AWE64 / EAX / 5.1 i više:** 64 MIDI glasa ili više, sobe u stilu EAX-a i 3D zvuk (OpenAL Soft), 5.1/7.1, malo kašnjenje (vrhunska kartica klase ASIO, vidi niže) |
| **Ekran** | 1024×768 ili 1920×1080, efekti isključeni | 1920×1080 | 4K, ili više ekrana |
| **Paljenje** | BIOS ili UEFI | UEFI (radi i BIOS) | UEFI, Secure Boot po izboru ([SECURE-BOOT.sr.md](SECURE-BOOT.sr.md)) |

**Možda se pokrene, nije podržano:** jednojezgarni 64-bitni procesori, AMD Athlon 64 i Opteron (2003), Intel Pentium 4 i Pentium D sa EM64T (2004–2005). Jezgro može da krene na njima (x86-64 nivo 1), ali su ispod minimuma: niko ih ne testira i greške nađene samo na njima ne popravljaju se prve. **Ne mogu nikako:** 32-bitni procesori (P6: Pentium Pro/II/III, Pentium M, Core Duo/Solo, 32-bitni Pentium 4, K6, Cyrix, Atom N270/N280), jer je jezgro samo 64-bitno ([INSTALLER.sr.md](INSTALLER.sr.md), *Neo for Retro PC*).

**Referenca za Maksimum** je test računar samog projekta: AMD Ryzen Threadripper PRO 3945WX (Zen 2, 12 jezgara / 24 niti), ploča ASUS WRX80 Creator R2.0, 64 GB DDR4-3200, Intel Arc B580 (Battlemage, 12 GB), 1920×1080 kao željeni ekran ([TEST-MACHINES.sr.md](TEST-MACHINES.sr.md)). Zen 2 računar je i referenca za Optimalno.

**Granice današnjeg jezgra na starim računarima:** za instalaciju na disk za sada treba NVMe (AHCI za SATA je planiran, IDE/PATA i SCSI/SAS su koraci 410–411 niže); USB je samo xHCI, pa starim pločama treba PS/2 tastatura ili USB legacy režim firmvera; firmver koji kreće u x2APIC režimu još nije podržan. 3dfx Voodoo, AGP i stare PCI kartice nemaju posebnu podršku: samo framebuffer, gde BIOS kartice nudi VESA režime.

### Tri generacije, tri skupa klasa

„Leti na svakoj klasi” znači da je sistem podešen za **najbolje iz svake generacije**, ne samo za najnoviji računar. Optimizacije i samopodešavajući profili (odeljak 5) prave se za tri generacije klasa. Svaka generacija ima početnu i visoku klasu; profil prati generaciju, a klasa unutar nje dodaje jezgra, memoriju i keš.

| Generacija | Procesori (početna → visoka klasa) | Memorija (procena) | Najbrže skladište te generacije | Grafika | Profil |
| --- | --- | --- | --- | --- | --- |
| **Stara (2005–2011)** | Athlon 64 X2, Core 2 Duo → Phenom II X6, Core 2 Quad, prvi Core i7 (Nehalem) | 4 GB → 8–16 GB (DDR2/DDR3) | IDE/PATA UDMA/133 (133 MB/s) → SATA II (300 MB/s), prvi SATA SSD-ovi (od 2008, oko 250 MB/s); Ultra320 SCSI (320 MB/s) ili SAS 3 Gb/s na radnim stanicama | OpenGL 2.1 – 3.3 | **Minimum** |
| **Srednja (2012–2018)** | Core i3/i5 2.–8. gen., FX, Ryzen 1000/2000 → Core i7/i9, Xeon E5, Threadripper 1000/2000 | 8 GB → 32 GB (DDR3/DDR4) | SATA III SSD (oko 550 MB/s) → NVMe PCIe 3.0 (od oko 2015, oko 3,5 GB/s); SAS 12 Gb/s na serverima | OpenGL 4.x, Vulkan 1.0–1.1 | **Optimalno**, sa lakšim efektima i kešom (*preporučeni* korak) |
| **Nova (od 2019)** | Ryzen 3000+ (Zen 2), Core 10. gen. → Threadripper / Threadripper PRO, Core i9 / Core X | 16 GB → 64–128 GB i više (DDR4/DDR5) | NVMe PCIe 3.0 (Intel 10. gen.) / PCIe 4.0 (Zen 2, oko 7 GB/s) → PCIe 5.0 (od 2022, oko 14 GB/s), više diskova | Vulkan 1.2–1.4 | **Optimalno** (početna) i **Maksimum** (visoka) |

Drajveri za skladište po generaciji: NVMe radi danas; AHCI (SATA) je planiran; IDE/PATA (legacy režim) i SCSI/SAS (klasa LSI/Adaptec, *treba proveriti*) su novi koraci 410 i 411. Do tada se stari diskovi čitaju preko drajvera Linux kutije, ili sistem radi sa USB stika u memoriji.

## 2. Tri nivoa na ARM-u (neprovereno, nepopravljeno)

**Stanje ARM-a:** nijedan programer još nema Raspberry Pi 5 ni drugu ARM ploču. Svaki ARM red niže je plan, **neproveren i nepopravljen**; poznata greška jezgra na ARM grani („unknown instruction” iz EL1) još je otvorena ([TEST-MACHINES.sr.md](TEST-MACHINES.sr.md)). ARM testeri su vrlo dobrodošli.

| | **Minimum** | **Optimalno** | **Maksimum** |
| --- | --- | --- | --- |
| **Ploča / procesor** | **Raspberry Pi 3** (Cortex-A53, ARMv8.0) ili **Raspberry Pi 4** (Cortex-A72) | **Raspberry Pi 5** (Cortex-A76), 8 GB, i slične ploče (klasa RK3588) | Najjače ARM mašine sa otvorenim drajverima: Ampere Altra / AmpereOne radne stanice, Snapdragon X laptopovi gde postoje Linux drajveri (*treba proveriti*) |
| **Memorija (procena)** | 1 GB (Pi 3: samo sto i Neo programi), 4 GB (Pi 4) | 8 GB (16 GB za video) | 32 GB ili više |
| **Najbrže skladište klase** | microSD, oko 20–40 MB/s (Pi 3, USB 2.0 diskovi); SSD preko USB 3.0, oko 350 MB/s (Pi 4) | NVMe preko PCIe 2.0 x1 na Pi 5 (oko 450 MB/s; PCIe 3.0 x1 oko 900 MB/s, nezvanično, *treba proveriti*); NVMe PCIe 3.0 na RK3588 pločama | NVMe PCIe 4.0 na Ampere radnim stanicama |
| **Grafika** | OpenGL 2.1 preko Mesa `vc4` (Pi 3) ili `v3d` (Pi 4) (*treba proveriti*) | Vulkan 1.2 ili noviji preko Mesa `v3dv` (Pi 5) (*treba proveriti*) | Najnoviji Vulkan PCIe ili ugrađene grafike sa otvorenim drajverima |
| **Zvuk** | Nivo SB16: HDMI ili 3,5 mm priključak, stereo PCM, softverski MIDI | Nivo AWE32: wavetable MIDI sa SoundFontovima | Nivo AWE64 / EAX / 5.1, višekanalni zvuk preko USB-a ili HDMI-ja |

**Tri ARM generacije:** **stara** klasa Pi 3 (2016, Cortex-A53) → Minimum; **srednja** klasa Pi 4 / RK3399 (2018–2019, Cortex-A72) → Minimum sa lakim efektima; **nova** klasa Pi 5 / RK3588 (2022–2023, Cortex-A76) → Optimalno; ARM serverske klase (Neoverse N1 i noviji) → Maksimum. ARM verzija za osnovu uzima ARMv8.0, pa je i Pi 3 može pokrenuti; brži kod za ARMv8.2 i novije bira AutoTune ([FEATURES.sr.md](FEATURES.sr.md)).

## 3. Zvuk: šta ovde znače imena Sound Blaster kartica

NBPOS koristi imena Sound Blaster kartica kao laku **meru onoga što čujete**, kao što su to nekad radile PC igre. To ne znači da je potrebna kartica iz devedesetih, a današnji računari nemaju ISA slot. Sav zvuk ide kroz zvučni sistem **Sonic Weapon** ([MUSIC.sr.md](MUSIC.sr.md)), koji daje iste mogućnosti na bilo kom savremenom zvučnom čipu (Intel HDA, USB zvuk, HDMI).

| Nivo | Originalna kartica | Šta je donela | Šta **nije** imala | Kako to daje NBPOS |
| --- | --- | --- | --- | --- |
| **Minimum: SB16** | Sound Blaster 16 (Creative, 1992, ISA) | 16-bitno stereo snimanje i puštanje do 44,1 kHz, FM sinteza (OPL3), MPU-401 MIDI priključak | Nema wavetable sintezu na samoj kartici | Stereo PCM na bilo kom čipu; MIDI preko FluidSyntha sa malim SoundFontom; OPL3 preko FM emulatora za stare igre |
| **Optimalno: AWE32** | Sound Blaster AWE32 (Creative, 1994, ISA) | SB16 kompatibilnost plus **EMU8000** wavetable sintisajzer: **32 glasa**, **SoundFont** banke učitane u memoriju kartice (512 KB na ploči, više uz SIMM module na dugim modelima), hardverski reverb i chorus | **Nema EAX** (EAX je došao 1998. sa PCI karticom Sound Blaster Live!), nema 3D pozicioni zvuk, nema izlaz 5.1, samo ISA | FluidSynth sa SoundFont 2 bankama, 32 glasa ili više, uključeni reverb i chorus |
| **Maksimum: AWE64, EAX, 5.1** | Sound Blaster AWE64 (1996/97, ISA) za MIDI; Sound Blaster Live! (1998, PCI) za EAX; Live! 5.1 (2000) i Audigy (2001) za 5.1 | AWE64: **64 glasa** (32 u hardveru, 32 u softveru), SoundFont 2. Live!/Audigy: **EAX** efekti prostora, izlaz 5.1, kasnije ASIO drajveri za muzičke programe | Sam AWE64 **nema EAX ni 5.1**: to su posebne, kasnije kartice. Nijedna kartica nije „AWE64 + EAX + 5.1” | 64–256 glasova u FluidSynthu, sobe u stilu EAX-a i 3D zvuk preko **OpenAL Soft** (EFX), 5.1 i 7.1 preko HDMI-ja, USB-a ili HDA, put sa malim kašnjenjem preko PipeWire / JACK |

**ASIO, standard vrhunskih zvučnih kartica (potvrđeno 30. novembra 2026).** Na nivou Maksimum kartica je vrhunska kartica sa podrškom za **ASIO**: Steinbergov standard *Audio Stream Input/Output* (1997) za vrlo malo kašnjenje, koji koriste studijske i vrhunske kartice (Creative Audigy i novije, ASUS Xonar, RME, Focusrite i druge). NBPOS podržava ASIO **izvorno** (niže), a i svim ostalim programima daje malo kašnjenje klase ASIO (nekoliko milisekundi) preko **PipeWire i JACK**. Rade kartice koje imaju Linux drajvere (kartice USB Audio Class skoro uvek).

**Prave stare kartice.** Izvorni drajveri za ISA Sound Blaster kartice (SB16, AWE32, AWE64) **nisu u planu** za sam sistem: odgovaraju samo veoma starim pločama. U Arkadi DOSBox i 86Box/PCem **emuliraju** SB16 i AWE32 za stare igre i demoe ([GAMES.sr.md](GAMES.sr.md)). PCI Live!/Audigy kartice možda će kasnije raditi preko drajvera Linux kutije (`snd-emu10k1`, *treba proveriti*).

### Izvorni ASIO [lite] (dodato 2. decembra 2026)

NBPOS **izvorno govori ASIO**: ASIO 2 interfejs za drajvere je deo sistema, ne samo most iz Windowsa. Muzički program napravljen za NBPOS otvara ASIO uređaj direktno, isto kao na Windowsu, i dobija bafere same kartice bez miksera između.

- **Zašto je moguće:** u oktobru 2025. Steinberg je objavio ASIO SDK pod dvostrukom licencom, sopstvenom ili **GPLv3**, pa GPLv3 sistem kao što je NBPOS može da nosi ASIO u sopstvenom kodu ([LibreArts](https://librearts.org/2025/11/steinberg-relicenses-vst3-and-asio/), [heise](https://heise.de/-10963451); tačna verzija SDK-a i uslovi *treba proveriti* pre kodiranja). VST 3 je u isto vreme prešao na MIT licencu (VST 3.8), pa muzički programi mogu izvorno da učitavaju i VST 3 dodatke.
- **Kako radi:** servis *Neo ASIO* u Sonic Weaponu. Sa karticom razgovara preko puta sa malim kašnjenjem (prvo ALSA direktno u Linux kutiji, kasnije sopstveni drajveri Tvrđave) i nudi svaku karticu kao ASIO uređaj sa njenim pravim ulazima, izlazima, frekvencijama (44,1 do 192 kHz gde ih kartica ima) i veličinama bafera (32 do 2048 uzoraka). Jedan program može da uzme karticu u **isključivom režimu** za najmanje kašnjenje; sve ostalo i dalje svira preko PipeWire kada to nije slučaj.
- **Podešavanja › Zvuk › ASIO:** kartica, veličina bafera, frekvencija, kašnjenje u oba smera u milisekundama (izmereno, ne pogođeno), direktno praćenje gde ga kartica ima i *Daj ovu karticu samo jednom programu*.
- **Windows programi** u Linux kutiji koriste isti uređaj preko **WineASIO**, pa Reaper, programi klase Cubase i drugi vide jedan ASIO uređaj bilo da su izvorni ili ne (*treba proveriti* za svaki program).
- **Koje kartice:** svaka kartica sa Linux drajverom: USB Audio Class 2 interfejsi (Focusrite, MOTU, Behringer, većina class-compliant), RME HDSPe i Babyface (Linux drajveri, *treba proveriti*), ASUS Xonar (`snd-oxygen` / `snd-virtuoso`), Creative Audigy i X-Fi (`snd-emu10k1`, `snd-ctxfi`). Na običnom HDA čipu na ploči ASIO takođe radi, sa većim baferima.
- **Na svakom nivou:** ASIO postoji od Minimuma naviše; profil Maksimum sam bira najmanji stabilan bafer (proba manje i vraća se korak nazad posle prvog prekida zvuka).

**Inspirisano:** Steinberg ASIO (Cubase VST, Windows i Mac OS, 1997), standard malog kašnjenja studijskih kartica; JACK (Linux, 2002); AHI, jedan zvučni interfejs za svaku Amiga karticu (AmigaOS, 1996).

| Korak | Posao |
| --- | --- |
| 1048 | Servis Neo ASIO: ASIO 2 interfejs iz GPLv3 SDK-a preko puta Sonic Weapona sa malim kašnjenjem; isključivi režim; jedan test program koji snima i pušta |
| 1049 | Podešavanja › Zvuk › ASIO: kartica, bafer, frekvencija, izmereno kašnjenje u oba smera, direktno praćenje; profil Maksimum nalazi najmanji stabilan bafer |
| 1050 | WineASIO most za Windows muzičke programe u Linux kutiji; izvorno učitavanje VST 3 dodataka za NBPOS muzičke programe |

Oko **5 čovek-meseci**: servis 2,5, podešavanja i traženje bafera 1, WineASIO i VST 3 1,5.

## 4. Grafika: šta crta svaki nivo

- **Minimum, OpenGL 2.1:** crtaju se sto, prozori i Dijana; senke, zamućenje i animacije prozora su isključeni; programi iz Linux kutije crtaju softverski (Mesa llvmpipe) kada je kartica prestara. Bez ikakvog drajvera sto i dalje radi na UEFI/VBE framebufferu, kao danas.
- **Optimalno, Vulkan (ili OpenGL 3.3):** svi efekti stola na 1920×1080 i 60 Hz; OpenGL programi rade preko Zinka na Vulkanu; D3D igre preko DXVK u Linux kutiji.
- **Maksimum, najnoviji Vulkan:** 4K ili više ekrana sa svim efektima, hardversko kodiranje videa, ray tracing gde ga kartica ima, računanje na grafičkoj za pregled i medije.

**Efekti po nivou i ko ih crta.** Na Minimumu sve crta procesor; od Optimalnog naviše, Neo RTG ([GRAPHICS.sr.md](GRAPHICS.sr.md)) predaje crtanje grafičkoj kartici. Sve su procene.

| Efekat | Minimum (crta procesor) | Optimalno (Neo RTG na grafičkoj) | Maksimum (Neo RTG, najnoviji Vulkan) |
| --- | --- | --- | --- |
| Pomeranje prozora i povlačenje ekrana (Amiga stil) | Okvir dok se vuče, pun prozor po puštanju | Puni prozori na 60 Hz | Puni prozori na punoj frekvenciji ekrana (120 Hz i više) |
| Senke, zaobljeni uglovi, providnost | Isključeno (ravne ivice) | Uključeno | Uključeno, mekše senke |
| Zamućenje iza menija i Trake | Isključeno | Uključeno, lako | Uključeno, puno |
| Klizanje u Traku, animacije otvaranja i zatvaranja | Isključeno, ili kratko i jednostavno kad procesor ima mesta | Uključeno | Uključeno, glatkije krive |
| Dijanina animacija | Pikselart, malo sličica | Vektorski crtež, sve sličice | Vektorski crtež, sve sličice, u 4K |
| Pozadina | Mirna slika | Mirna ili sporo pokretna | Pokretne i žive pozadine |
| Sličice i pregledi | Pravi ih procesor u pozadini, male | Pravi ih grafička, brzo | Pravi ih grafička, i pregledi videa |
| Puštanje videa | Do 720p–1080p preko procesora (zavisi od kodeka) | Hardversko dekodiranje gde ga kartica ima (H.264, HEVC, VP9) | Hardversko dekodiranje i kodiranje, i AV1 (Arc B580) |
| Više ekrana | Jedan ekran | Dva ekrana | Više ekrana i video zid |

Nivo **Mira** i *smanjeno kretanje* isključuju animacije na svakom nivou. Po delu znači da jak procesor sa starom karticom dobija grafički profil Minimum, ali profil jezgara i keša Maksimum.

Sam plan grafike (Vulkan 1.4 kao osnova, OpenGL preko Zinka, Glide kao retro režim, Neo RTG) je na posebnoj strani, [GRAPHICS.sr.md](GRAPHICS.sr.md).

## 5. Prepoznavanje nivoa i samopodešavajući profili [lite]

Pri svakom paljenju NBPOS **sam pronalazi svoj nivo** i bira odgovarajući profil. Korisnik nikad ne mora da zna reči „SSE2” ili „Vulkan”.

**Šta se proverava (za manje od sekunde, pre stola):**
- **Procesor:** CPUID na x86_64 (x86-64-v1, v2, v3 ili v4; AVX2, AVX-512), ID registri na ARM-u (ARMv8.0, v8.2 i noviji), broj jezgara i niti.
- **Memorija:** ukupna i slobodna.
- **Grafika:** veličina framebuffera, pa (kada drajver postoji) verzija Vulkana i verzija OpenGL-a.
- **Zvuk:** pronađeni zvučni čipovi, broj izlaznih kanala i da li postoji put sa malim kašnjenjem.
- **Disk:** hard disk, SSD ili NVMe, i njegova brzina iz kratkog testa čitanja.

**Tri profila** (po jedan za svaku generaciju, odeljak 1). Svaki deo može biti na drugom nivou; profil se postavlja **za svaki deo posebno**, a sto pokazuje ukupni nivo kao najniži od važnih.

| Podešavanje | Profil Minimum | Profil Optimalno | Profil Maksimum |
| --- | --- | --- | --- |
| Ekran | 1024×768 ili 1920×1080 | 1920×1080 (podrazumevano na test računaru) | Prava veličina ekrana, do 4K i više ekrana |
| Efekti stola | Isključeni (bez senki, zamućenja i animacija); visok nivo Mira | Svi efekti na 60 Hz | Svi efekti, visoka frekvencija osvežavanja |
| Zvuk | Stereo, 44,1 kHz, 16 MIDI glasova, mali SoundFont | Stereo ili 5.1, 48 kHz, 32–64 glasa, reverb i chorus | 5.1/7.1, 48–96 kHz, 64–256 glasova, sobe u stilu EAX-a, malo kašnjenje |
| Keš | Mali (samo sličice i strane pomoći) | Srednji (sličice, pregledi, keš za pokretanje Linux kutije) | Veliki (i proxy fajlovi za video i unapred prevedeni programi) |
| Korišćena jezgra | Sva jezgra, pozadinski poslovi samo kad sistem miruje | Sva jezgra, pozadinski poslovi niskog prioriteta | Sva jezgra i niti; teški poslovi (Kdenlive, prevođenje) raspoređeni na sve |
| Linux kutija | Pokreće se samo na zahtev, mali programi | Pokreće se u pozadini posle stola | Pokreće se rano; više kutija odjednom |
| AutoTune | Osnovna verzija | Verzije x86-64-v3 / ARMv8.2 | Verzije x86-64-v3/v4, PGO ponovna gradnja posle dana korišćenja |

**Kada se hardver promeni** (nova grafička kartica, više memorije, USB zvučna kartica) nivo se ponovo proverava i mala poruka kaže šta se promenilo: *„Pronađena nova grafička kartica. Efekti stola su sada uključeni (Optimalno).”* Ništa se ne menja tiho usred rada.

**Korisnik uvek može da pregazi izbor:**
- **Podešavanja › Ovaj računar › Nivo:** pokazuje nivo pronađen za svaki deo (procesor, memorija, grafika, zvuk, disk) sa zelenom, žutom ili crvenom oznakom, i izbor *Automatski* (podrazumevano), *Minimum*, *Optimalno* ili *Maksimum*, za ceo sistem ili za jedan deo.
- **Pri paljenju:** držanje **Shift** u boot meniju nudi *Pokreni sa profilom Minimum* (bezbedno paljenje posle lošeg drajvera ili podešavanja).
- **U Neo DOS-u:** `LEVEL` pokazuje pronađene nivoe; `LEVEL SET MINIMUM`, `LEVEL SET OPTIMAL`, `LEVEL SET MAXIMUM` ili `LEVEL SET AUTO` ga menja; `LEVEL SET SOUND MAXIMUM` menja jedan deo. Izbor se čuva u `ENVARC:Level` i pri paljenju čita u `ENV:Level` ([ADVANCED.sr.md](ADVANCED.sr.md)).
- **Za jedan program:** prozor *Informacije* programa može tražiti viši ili niži profil samo za taj program (na primer igra na Maksimumu na Optimalnom računaru).

**Inspirisano:** Windows Experience Index (Windows Vista, 2007), koji je ocenjivao svaki deo računara posebno; *Adjust for best performance* u Performance Options (Windows 2000/XP, 2000–2001); automatska grafička podešavanja u PC igrama i NVIDIA GeForce Experience „Optimise” (Windows, 2013); Android Go edition, profil za malo memorije koji bira sam uređaj (Android 8.1, 2018); i imena Sound Blaster kartica kao mera zvuka iz ekrana za podešavanje DOS igara (DOS, devedesete).

## 6. Koraci kodiranja i procena

Ovi koraci dolaze posle ostalih planiranih koraka; brojevi 400 do 411 su sačuvani za ovaj posao.

| Korak | Posao |
| --- | --- |
| 400 | Servis za prepoznavanje: CPUID / ARM ID registri, jezgra, memorija, framebuffer; rezultat u `ENV:Level` |
| 401 | Neo DOS komanda `LEVEL` (prikaz, `SET`, po delu) i `ENVARC:Level` **Prvi deo kodiran (17. decembar 2026), REAL-PC-TEST 4by.** |
| 402 | Strana Podešavanja › Ovaj računar › Nivo sa oznakama po delu i izborima za pregazivanje **Prvi deo kodiran (17. decembar 2026), REAL-PC-TEST 4by.** |
| 403 | Boot meni: Shift → *Pokreni sa profilom Minimum* **Prvi deo kodiran (17. decembar 2026), REAL-PC-TEST 4by.** |
| 404 | Profil stola: veličina ekrana, efekti uključeni/isključeni, nivo Mira, prema nivou **Prvi deo kodiran (17. decembar 2026), REAL-PC-TEST 4by.** |
| 405 | Profil zvuka u Sonic Weaponu: frekvencija, kanali, MIDI glasovi, veličina SoundFonta, reverb, sobe u stilu EAX-a (OpenAL Soft) |
| 406 | Profil keša i jezgara: veličine keša, prioritet pozadinskih poslova, pravilo pokretanja Linux kutije |
| 407 | Prepoznavanje grafike kad drajveri postoje: verzija Vulkana / OpenGL-a, Zink, rezerva llvmpipe |
| 408 | Provera promene hardvera pri paljenju i poruka u jednom redu **Prvi deo kodiran (17. decembar 2026), REAL-PC-TEST 4by.** |
| 409 | ARM nivoi (Pi 3/4, Pi 5, najjači ARM), neprovereno dok ARM tester ne javi |
| 410 | IDE/PATA drajver za disk (legacy režim) za računare stare generacije, pored planiranog AHCI drajvera |
| 411 | SCSI/SAS drajver (klasa LSI / Adaptec, *treba proveriti*) za radne stanice stare i srednje generacije |

Oko **8 čovek-meseci**: prepoznavanje 1, `LEVEL` i Podešavanja 1, sto i paljenje 0,5, profil zvuka 1, keš, jezgra i Linux kutija 0,5, prepoznavanje grafike 0,5, ARM 0,5, IDE/PATA drajver 1,5, SCSI/SAS drajver 1,5. Svaki korak sa testom paljenja ili testom snimka ekrana. Demo i video: planirani za neku kasniju prekretnicu, po pravilu za renderovanje (samo na prekretnicama).

## Konceptni hardver (odvojeno)

Neo 500, 2000 i 4000 i NeoPocket (konceptni hardver) nisu deo ovih nivoa. Njihove planirane specifikacije su samo u [CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md).

Vidi i [INSTALLER.sr.md](INSTALLER.sr.md), [GRAPHICS.sr.md](GRAPHICS.sr.md), [MUSIC.sr.md](MUSIC.sr.md), [FEATURES.sr.md](FEATURES.sr.md), [TEST-MACHINES.sr.md](TEST-MACHINES.sr.md).
