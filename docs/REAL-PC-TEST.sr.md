# Proba Neo Boing Platinum OS na pravom računaru

[English](REAL-PC-TEST.md) · **Srpski** · 28. novembar 2026.

ISO se pali u QEMU-u posle svake izmene. Ono što QEMU ne može da pokaže je kako se ponaša na pravim mašinama: drugi USB kontroleri, drugi firmver, druge ACPI tabele. Ova stranica je za svakoga ko želi da proba i da nam javi šta se desilo. Traje desetak minuta i ništa ne upisuje na tvoje diskove.

## Šta ti treba

- Računar sa x86_64 procesorom (Intel ili AMD), BIOS ili UEFI.
- USB ključ od 64 MB ili više; sve na njemu biće obrisano.
- USB tastatura i miš (radi i PS/2).
- Telefon, da fotografišeš ekran.

## Šta da očekuješ na svom računaru

Slika je za sada samo za x86_64; ARM slika za Raspberry Pi 5 dolazi kasnije. Najviše želimo izveštaje sa mašina koje su merilo za NBPOS: bilo koji PC sa **AMD Zen 2** (Ryzen 3000 i Zen 2 APU kao Ryzen 5 4600G ili 4500U) i bilo koji PC sa **Intel Core 10. generacije** (kao i5-10400). Stariji i noviji računari su takođe dobrodošli.

| | Današnja slika (ova proba) | Planirani 1.0 (procena) |
| --- | --- | --- |
| AMD Zen 2 (npr. Ryzen 5 3600), 16 GB, referenca | od GRUB-a do stola za par sekundi; sto na 800 x 600; Neo DOS, miš, Dijana | oko 5–8 s do stola; 4K na 60 Hz sa svim efektima (sa grafičkom karticom); 50 i više prozora |
| Intel Core 10. gen. (npr. i5-10400), 16 GB | isto kao Zen 2 | oko 5–8 s; 1440p sa svim efektima na UHD 630, 4K sa manje; oko 40 prozora |
| Raspberry Pi 5, 8 GB, minimum | još ne (nema ARM slike) | oko 10–15 s sa SSD-a; 1080p sa svim efektima; oko 15–20 prozora |
| Stari PC (Neo Oživi, otprilike od 2012, 2 GB ili više) | trebalo bi da stigne do stola ako firmver da 800 x 600 | radi sa isključenim efektima |

Cela procena, sa programima, igrama, emulatorima i lokalnim modelima, je u [FEATURES.sr.md, odeljak 4](FEATURES.sr.md#4-performanse-na-današnjem-hardveru-procena). Tvoj izveštaj pretvara ove procene u merenja.

## Štampači i skeneri koje prvo testiramo

| # | Uređaj | Šta da probaš | Od kad |
| --- | --- | --- | --- |
| 1 | **HP LaserJet MFP M139-M142** (vlasnikov štampač, štampa, kopira, skenira) | štampa preko Wi-Fi-ja i USB-a, ručno obostrano, nivo tonera na Traci, skeniranje preko Wi-Fi-ja (eSCL), kopiranje iz Neo-a | koraci 708 do 711, 751 do 753, 721 (1.0, još nije kodirano) |
| 2 | Drugi HP LaserJet modeli (testeri ovde dopisuju svoj) | štampa srpske probne strane | koraci 708 do 711 |

## Imena test buildova

Ime fajla test builda je kratko; iste podatke, ispisane cele, pokazuju O sistemu (About) i `VER`.

`NBPOS-0.1-dev_NDOS-0.7_F-0.1.0_S-138_8762116_2026-11-30.iso` znači:

| Deo | Značenje |
| --- | --- |
| NBPOS-0.1-dev | Neo Boing Platinum OS, izdanje 0.1-dev |
| NDOS-0.7 | Neo DOS 0.7 |
| F-0.1.0 | Fortress (jezgro) 0.1.0 |
| S-138 | poslednji završen korak plana: 138 |
| 8762116 | build: commit na `main` od kog je napravljen |
| 2026-11-30 | datum builda |

Dosadašnji test buildovi:

| Build | Datum | Šta je novo |
| --- | --- | --- |
| 136a3f5 | 2026-11-30 | strane O sistemu i Pomoć, AVAIL po disku, ispravke restarta |
| bd0c3c4 | 2026-11-30 | ispravke iz petog izveštaja: About pokazuje CPU i RAM, MEM prvo u GB, Neo DOS u Neo meniju, Pomoć pokreće komande |
| 8762116 | 2026-11-30 | srpska ćirilica na tastaturi, točkić miša u Neo DOS-u |

## 1. Upiši sliku

Preuzmi `neo-boing-platinum-os-x86_64.iso` (ili ga napravi: `./scripts/make-usb-image.sh`) i upiši ga na ključ programom balenaEtcher, Raspberry Pi Imager, Rufus u **DD režimu**, ili sa `dd if=… of=/dev/sdX bs=4M` na Linuksu.

## 2. Pokreni

1. **Windows sa BitLocker-om:** ako menjaš Secure Boot, Windows posle može da traži ključ za oporavak. Prvo nađi ključ (tvoj Microsoft nalog, „BitLocker recovery key").
2. Slika nije potpisana: **isključi Secure Boot** za probu, i uključi ga posle.
3. Izaberi ključ u jednokratnom meniju za pokretanje (često F8, F11, F12 ili Esc dok se računar pali).
4. GRUB pokazuje tri stavke **jednu sekundu** (pritisni ↓ da zaustaviš odbrojavanje). Prva, **Neo Boing Platinum OS**, pokreće radnu površinu. Druga, **text only**, ne pokreće radnu površinu nego ostavlja dnevnik podizanja na ekranu (beli znaci na crnom), pa je to ono što treba slikati kad prva stavka daje crn ekran; od koraka 445 iznad njega su ime, kratak red i boje izgleda. Treća pokreće samoproveru.

## 3. Šta treba da vidiš

- Radnu površinu: pozadinu, prozor Dobrodošli, pločicu Sat, prozor Neo DOS-a i Traku na dnu.
- **Dijanu** na Traci, desno od sredine, kako pozdravlja. Približi miš: njuška. Ne diraj miš pola minuta: zaspi.
- Kucanje ide u Neo DOS. Probaj `HELP`, `INFO`, `DIR`.
- Izvuci USB tastaturu i ponovo je utakni (ili u drugi port): treba da radi i dalje. Računaju se i portovi USB razdelnika (haba): prednja ploča, monitor, tastatura sa portovima.

## 4. Pročitaj šta je jezgro našlo

Pravi računar nema serijsku liniju sa koje bi se čitale poruke pri pokretanju, pa ih Neo DOS pokazuje na ekranu:

| Komanda | Pokazuje |
| --- | --- |
| `BOOTLOG` | prvih 20 redova; `BOOTLOG 2`, `BOOTLOG 3` … sledeće strane |
| `BOOTLOG USB` | samo redove o USB-u: kontroler, njegove prekide (MSI, MSI-X ili prozivanje), svaki uređaj |
| `BOOTLOG ACPI` | procesore, rutiranje prekida, da li gašenje radi |
| `BOOTLOG PCI` | koliko je uređaja i magistrala nađeno |
| `BOOTLOG Screen` | koji frejmbafer koristi radna površina |
| `USB` | USB uređaje koji su sada postavljeni, jedan po redu (port, oznake, brzina, šta je) |
| `PCI` | svaki PCI uređaj, jedan po redu (mesto, proizvođač:uređaj, klasa i njen naziv) |
| `CPU` | procesore: koliko ih radi i koliko je poslova svaki obavio (korak 124) |
| `BOOTLOG SMP` | da li su se pokrenula sva jezgra, sa njihovim lokalnim APIC brojevima |

Fotografiši svaku stranu `BOOTLOG`-a i ispis komandi `USB` i `PCI`, pa otkucaj `ENDCLI`: na računaru gde ACPI radi mašina se sama ugasi.

## 4b. Šta da probaš od koraka 121 do 125 (28. novembar 2026)

| Probaj | Očekuj | Ako ne radi, pošalji |
| --- | --- | --- |
| Pomeraj miš, klikni Sat ili prozor, prevuci naslovnu traku | strelica prati, klikovi pogađaju | `USB` (red za miš kaže „boot protocol" ili „report protocol, 16-bit movement") i `BOOTLOG USB` |
| Gejmerski miš, drugi miš, KVM prekidač ili tablet | svi pomeraju strelicu; tablet (apsolutne pozicije) je stavlja tamo gde pokažeš | isto, i marku i model miša |
| U Neo DOS-u otkucaj `abc`, pa Ctrl+X | red se obriše (AmigaDOS); Ctrl+A i Ctrl+E idu na početak i kraj reda, Ctrl+C ga odbacuje uz `***Break` | koji taster nije uradio ništa |
| Numerička tastatura, Page Up/Down, F1 do F4 | numerička kuca cifre (Num Lock se smatra uključenim); ostali još ništa ne rade, ali više ne kucaju zalutala slova | |
| Otvori prozor programa (Neo meni, O sistemu; ili `RUN hello-window`), klikni njegov X | zatvori se; dva klika na X kod programa koji se zaglavio: zatvori se svejedno | fotografiju ako prozor ostane |
| `CPU` | na Threadripper PRO 3945WX: **24 processors running of 24 listed** (12 jezgara, po dve niti), svaki sa nekim poslovima iz samoprovere (`neo.test`) ili 0 pri običnom startu (već provereno u ranijim izveštajima, kao i `USB`) | ispis `CPU` |
| `BOOTLOG SMP` (novi test) | jedan red: **SMP: 24 processors listed, 24 running (local APIC IDs …)**, bez „did not start" i bez „only the first is used" | fotografiju tog reda |
| Brzo vuci prozor po ekranu | glatkije nego pre: ekran se sad piše u naletima (write-combining) | javi ako je gore, ili ako slika „cepa" |

Ako se računar zaledi ili restartuje odmah posle reda `Timer running at 100 Hz`, krivac su ostala jezgra: u GRUB meniju pritisni `e`, dodaj ` neo.onecpu` na kraj reda `multiboot2` i pritisni F10; javi nam.

## 4c. Šta da probaš od koraka 126 do 130 (29. novembar 2026)

| Probaj | Očekuj | Ako ne radi, pošalji |
| --- | --- | --- |
| `CPU` | poslednji red: **24 of 24 with a block, TSS and syscall stack of their own** (svaki procesor ima svoj blok, TSS i syscall stek) | ispis `CPU` |
| Brzo vuci prozor programa (`RUN hello-window`) | prati strelicu; program ga ne crta ponovo | reci ako kasni ili ostavlja tragove |
| Klikni kutijicu ekrana (treća kutijica zdesna na naslovnoj traci) ili pritisni Win+F | prozor ispuni ekran, pikseli veći i oštri, na crnom | fotografiju |
| Povuci naslovnu traku ekrana nadole i pusti | Sto se vidi iznad njega, ekran ostaje gde si ga pustio | fotografiju |
| Win+M, Win+M; kutijica dubine na desnom kraju | ekran ode iza Stola i vrati se | koji taster nije radio |
| Win+H, pa Win+Tab | prozor sklizne u svoje dugme na Traci, pa isklizne nazad | reci ako skoči umesto da klizi |
| Win+W | prednji prozor se zatvori (program se prvo pita) | |

## 4d. Šta da probaš od koraka 131 do 133 (29. novembar 2026)

| Probaj | Očekuj |
| --- | --- |
| `WRITE test.txt zdravo`, pa `TYPE DH0:test.txt` | „(BOOT: is read only, so this goes to DH0:test.txt)“, pa `zdravo` |
| `VER`, `MEM`, `TASKS` | verzija; RAM slobodan, zauzet i ukupno (MiB); red za svaki zadatak |
| `BOOT.LOG USB`, `BOOTLG` | USB redovi iz dnevnika pokretanja; „Did you mean BOOTLOG?“ |
| `HELP` | nijedna reč presečena na desnoj ivici prozora |

## 4e. Šta da probaš od koraka 134 do 136 (29. novembar 2026)

| Probaj | Očekuj |
| --- | --- |
| `SETENV SAVE boja plava`, pa `GETENV boja` | „boja = plava (kept in ENVARC:)“, pa `plava` |
| `DELETE DH0:envarc/boja` | „ENVARC: keeps your saved settings and is protected.“ |
| ponovno pokretanje, pa `GETENV boja` | pri pokretanju „ENV: has 1 setting from ENVARC:“, pa `plava` (na računaru čiji disk nije Neo disk, DH0: je u memoriji, pa nestaje posle gašenja) |
| `UNSETENV SAVE boja` | „boja is gone from ENV: and ENVARC:“ |
| `VER`, `VER ALL` (korak 137) | izdanje sa datumom i commit-om test builda; verzija svakog programa. **Stavi redove iz `VER` u svaki izveštaj.** |

## 4f. Spisak testova za build posle trećeg izveštaja (30. novembar 2026)

Štikliraj svaki i pošalji sliku gde piše.

1. `VER ALL`: prvi red daje build (datum, commit); svaki program ima verziju, `runner 0.2` ceo (bilo je `runne`).
2. `VER Neo DOS`, `VER neodos`, `VER kernel`, `VER ALL:` odgovaraju.
3. Neo meni › Restart: ekran pokaže `Restart: chipset warm reset...` i računar se ponovo pokrene. Ako se umesto toga ugasi, prvo slikaj poslednje redove.
4. **Shift + Alt + Alt** (bilo koji Shift, oba Alt tastera) restartuje; Ctrl+Alt+Del restartuje. Zapiši koja tastatura (USB ili PS/2). Ctrl+Win+Esc samo ako Win taster nije zaključan.
5. Neo meni › Laku noć gasi računar.
6. `AVAIL` daje jedan red (šta je slobodno); `MEM` tabelu sa GB i %.
7. `PROCS` (i `TASKS`) počinju sa „N processes: ...“ i nabrajaju ih; pločica Merač piše *Procesi · Processes*.
8. `SETENV SAVE test hello`, pa Restart, pa `GETENV test` kaže `hello`.
9. `BOOTLOG` pokazuje sve redove; `BOOTLOG 2` jednu stranu; `BOOTLOG usb` USB redove.
10. `CPU` pokazuje 24 od 24 na Threadripper-u.
11. Strelice gore i dole vraćaju ranije komande; pogrešno otkucana komanda dobija „Did you mean“.
12. Prozori: umanji i vrati sa Trake, zatvori sa X, vuci za naslov; Neo DOS preko prozora Dobrodošlice se čisto crta na ivici (slika).
13. Sat na Traci i pločica Sat otkucavaju.
14. `AVAIL` nabraja RAM, `DH0:` (ako ima diska) i `BOOT:` samo za čitanje; Merač pokazuje RAM u GB.
15. `VER` kaže `Kernel: Fortress 0.1.0`.
16. Neo meni › O sistemu pokazuje sistem, build (datum, commit) i verziju jezgra; Pomoć pokazuje stranu pomoći i Dijanin savet (svaki put novi).
17. Na USB stiku `guide/index.html` otvara vodič na drugom računaru.

Sledeći build (još nije u ovom): animacija zatvaranja prozora, dugme za zatvaranje na vidžetima, ICE Look i prekidač izgleda.

## 4g. Spisak testova za build posle petog izveštaja (30. novembar 2026)

1. Neo meni › O sistemu: ime procesora, jezgra, niti i RAM u GB (na Threadripperu 12 jezgara, 24 niti, 63.x GB); `VER` pokazuje iste dve linije.
2. `MEM` počinje sa „RAM: x GB of y GB in use (z%), w GB free.“, a tabela sledi pod „Details“.
3. `AVAIL DH0:`, `AVAIL BOOT:`, `AVAIL RAM:` pokazuju samo taj; ispod 1 GB samo u MiB.
4. Merač pokazuje broj procesa (natpis *Procesi · Proc.*).
5. Kalkulator je desno, ispod Merača.
6. Zatvori Neo DOS sa X: ide na Traku. Neo meni › Neo DOS ga vraća, napred.
7. Neo meni › Pomoć: klikni na red (na primer MEM): Neo DOS dolazi napred i izvrši ga; Dijana njuška i odgovori.
8. Ctrl+Alt+Del sa Del pored Home i End restartuje; cifre iznad slova kucaju cifre u Neo DOS-u i Kalkulatoru. (Numerička tastatura nije potrebna; preskoči je ako je nemaš.)
9. Shift + Alt + Alt restartuje (meki reset koji se koristi; ne treba mu Win taster).

Sledeći build: brži restart, menjanje veličine prozora, ICE Look i prekidač izgleda.

## 4h. Sledeći build: ćirilica i točkić (30. novembar 2026)

1. Levi Alt + Shift dva puta: Traka pokazuje СР; Q W E kucaju љ њ е; još jednom: US.
2. Klik na kućicu rasporeda na Traci ide US › SR › СР › US.
3. U Neo DOS-u otkucaj `bootlog`, pa okreni točkić nagore iznad prozora: vraćaju se stariji redovi, desno se vidi traka; pritisni taster: vraća se živ ekran.

## 4i. Sledeći build: fixevi iz šestog izveštaja (30. novembar 2026)

1. Levi Alt + Shift: SR; još jednom: US. Ćirilica (СР) je sakrivena do pune podrške za ćirilicu; klik na kućicu na Traci ide US › SR › US.
2. `AVAIL`: RAM prvo u GB, pa u MiB.
3. `AVAIL DH0:` piše "(in memory: no Neo disk on this PC yet, gone at restart)". DH0: još nije tvoj SSD: nema drajvera za upis na SSD/USB; to je disk od 16 MiB u RAM-u.
4. `SETENV SAVE test hello` dodaje napomenu da ENVARC: na ovom računaru traje do restarta. Posle Restarta `GETENV test` sa "not set" je zasad očekivano; RAD: (preživljava soft reset) ili upis na USB stick to rešava kasnije.
5. X na Neo DOS-u ga i dalje spušta u taskbar; Neo meni ga vraća. X će ga zatvoriti (i osloboditi memoriju) kad stigne click-to-front.

6. `CPU`: broj procesora mora da odgovara nitima tvog CPU-a (Threadripper 3945WX: 24). Jedan stariji build je pokazao jedan manje. Takođe `SMP` (novo, ili `BOOTLOG smp`): red sa starta "SMP: N processors listed, N running" pa CPU spisak.
7. `USB`: spisak USB uređaja (tastatura, miš, hubovi, stick); uporedi sa onim što je uključeno.

8. Veličina prozora: iznad desne ili donje ivice prozora pokazivač postaje kosa dvostruka strelica; povuci ugao ili ivicu da prozor bude veći ili manji; Neo DOS tada pokazuje više (ili manje) kolona i redova. Dupli klik na **naslovnu traku** (traka sa imenom): prozor popuni radnu površinu; još jedan dupli klik: vraća se.

9. ICE Look (korak 149): u Neo DOS-u otkucaj `SETENV look ice`: cela radna površina dobija QL boje (crna površina, zelene naslovne trake i Traka, crvene ivice) dok sve radi dalje; **Win+L** ili stavka **Izgled · Look** u Neo meniju prebacuje tamo-amo; `SETENV SAVE look ice` ga čuva za sledeći start (do restarta na računaru bez Neo diska).

10. Roots izgled (koraci 382, 385): `SETENV look roots`: prozori boje peska, zlatna Traka, tanke crvene, zlatne i zelene pruge; Win+L ide kroz Neo Silver, ICE i Roots; probaj `ONELOVE`, `ROOTS`, `DUB`, `SKANK`, `IRIE`.

## 4j. Tasteri za reset i bez numeričke tastature (2. decembar 2026)

Meki reset je sada svuda **Shift + Alt + Alt**; tvrdi reset ostaje **levi Shift + desni Shift + Esc**. Nijedan test ne traži numeričku tastaturu.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Drži levi Shift, pritisni levi Alt i desni Alt (AltGr) | računar se restartuje (meki reset) |
| 2 | Isto sa desnim Shiftom, i jednom prvo oba Alt, Shift poslednji | restartuje se svaki put |
| 3 | Levi Shift + desni Shift + Esc | računar se restartuje preko čipseta (tvrdi reset) |
| 4 | Ctrl+Alt+Del (Del pored Home i End) | restartuje se |
| 5 | Neo meni › Pomoć | red "Restart: Shift+Alt+Alt (Amiga) · Ctrl+Alt+Del" |
| 6 | `HELP` u Neo DOS-u, `BOOTLOG restart` | deo "Restart: Shift+Alt+Alt ..."; red "Restart keys: ..." |
| 7 | Cifre iznad slova u Neo DOS-u (`CALC 12*3`) i na pločici Kalkulator | cifre kucaju i računaju kao sa numeričke |
| 8 | Ako imaš PS/2 tastaturu: ponovo 1 i 3 | rade i tamo (novo u ovom buildu) |

Isto kao lista: 1) levi Shift + levi Alt + desni Alt restartuje; 2) i sa desnim Shiftom, i kad je Shift pritisnut poslednji; 3) levi Shift + desni Shift + Esc je tvrdi reset; 4) Ctrl+Alt+Del restartuje; 5) strana Pomoć navodi Shift+Alt+Alt; 6) Neo DOS `HELP` i `BOOTLOG restart` navode tastere za reset; 7) cifre u gornjem redu rade sve što i numerička; 8) na PS/2 rade i 1 i 3.

## 4k. Snimač ekrana, TEMP: i dugme za izgled (3. decembar 2026)

Novo u ovom buildu: `GRAB`, `RECORD` i `TEMP:` koji se sam čisti ([SCREEN-RECORDER.sr.md](SCREEN-RECORDER.sr.md)). Na pravom PC-ju slike za sada ostaju u memoriji (USB ključ stiže u koracima 526 i 527), pa se testira da li snima i kojom brzinom.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `GRAB` | `The screen is in TEMP:grab-001.qoi`, odmah (ispod sekunde) |
| 2 | `DIR TEMP:` | `t/grab-001.qoi`, oko 50 do 150 KB na 1920 x 1080 (65 KB je ispravno) |
| 3 | `RECORD 20`, pa pomeraj prozor, otvori Neo meni, kucaj u Neo DOS-u | sve ostaje glatko dok snima |
| 4 | `RECORD` dok snima, pa ponovo posle 20 s | `Recording take 01: N pictures so far`, pa `Take 01 has N pictures` (oko 100; manje znači da je PC sporiji od 5 u sekundi na toj veličini, javi nam N) |
| 5 | `RECORD 10 10` | oko 100 slika za 10 s; `RECORD STOP` u sredini ga zaustavlja |
| 6 | `TEMP` | fajlovi, koliko KiB zauzimaju i `RAM: has ... MiB free` |
| 7 | `TEMP CLEAN`, pa `TEMP` | `TEMP: is empty now (N files deleted)`, pa 0 fajlova |
| 8 | `SETENV SAVE TEMPHOURS 1`, restart, `TEMP` | `files older than 1 hours`; `TEMP:` je prazan posle restarta |
| 9 | `TYPE T:nista`, pa `T:` sam, pa `ASSIGN` | `RAM:t/nista: no such file` i red `(TEMP: and T: are both RAM:t/...)`: fajl ne postoji, poenta je da je `T:` postao `RAM:t/`; sam pokazuje `RAM:t/`; ASSIGN pokazuje `TEMP:` i `T:` |
| 9b | `TEMPHOURS`, `TEMPHOURS 2`, pa `RESTART` | sati; `Saved TEMPHOURS=2`; PC se ponovo pokreće |
| 10 | Klikni malo dugme sa tri boje levo od `US` na Traci, tri puta | ICE, pa Roots, pa opet Neo Srebro; Dijana kaže svako ime |
| 11 | Neo meni › Izgled, tri puta | ista tri izgleda; stavka kaže ime sledećeg |

Isto kao spisak: 1) GRAB odgovara odmah; 2) DIR TEMP: pokazuje sliku; 3) Sto ostaje gladak tokom RECORD 20; 4) RECORD kaže broj, oko 100 za 20 s; 5) RECORD 10 10 daje oko 100, RECORD STOP zaustavlja; 6) TEMP pokazuje fajlove i slobodan RAM; 7) TEMP CLEAN ga prazni; 8) TEMPHOURS menja starost, restart prazni TEMP:; 9) T: radi kao TEMP:; 10) dugme za izgled na Traci ide ICE, Roots, Srebro; 11) Neo meni › Izgled radi isto.

## 4m. Popravke snimača posle testa S-151b (3. decembar 2026)

Šta je promenjeno: slike se uzimaju sa Stola u RAM-u, ne iz video memorije, pa slika traje milisekunde umesto oko sekunde; snimak traje onoliko sekundi koliko je traženo.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `RECORD 10 10`, sačekaj 12 s, pa `RECORD` | `Take NN has` oko 100 slika i `They took 9.9 s: 10.0 pictures a second (asked for 10)` |
| 2 | `RECORD 20`, pa odmah `RECORD`, pa opet posle 20 s | prvo `Recording take NN: N pictures so far`, pa `Take NN has` oko 100 i red `They took ...` |
| 3 | `GRAB`, `DIR TEMP:` | oko 50 do 150 KB; strelica miša je na slici |
| 4 | `TYPE T:nista` | `RAM:t/nista: no such file` i `(TEMP: and T: are both RAM:t/; TEMP lists what is there)` |

Isto kao lista: 1) RECORD 10 10 daje oko 100 slika za 10 s; 2) RECORD kaže broj dok snima i stvarnu brzinu posle; 3) GRAB je 50 do 150 KB sa strelicom; 4) T: je RAM:t/, i Neo DOS to kaže.

## 4l. Brži boot i ekran pri paljenju (3. decembar 2026, koraci 444 do 446)

GRUB čeka jednu sekundu umesto tri, a kernel više ne čeka serijsku liniju, ekran ni svaki procesor. Ekran pri paljenju ima ime, jednu parolu i boje izgleda.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pokreni sa fleša, ne diraj ništa u GRUB-u | posle 1 sekunde prva stavka krene sama |
| 2 | Pokreni ponovo, pritisni ↓ u GRUB-u | odbrojavanje stane; može da se izabere *text only* |
| 3 | *text only* | gore *Neo Boing Platinum OS* krupnim slovima i jedan red ispod, na Neo Silver prelivu; dnevnik ispod |
| 4 | Neo DOS: `BOOTLOG time` | dva reda *Boot time: ...*: ms u kernelu i sekunde od paljenja; pošalji oba broja |
| 5 | `SETENV SAVE look roots`, pa restart (Shift+Alt+Alt) | (samo sa Neo diskom, DH0: na NVMe ostaje) ekran pri paljenju u bojama Korenja sa tri tanke pruge |
| 6 | `SETENV SAVE lang sr`, restart | red ispod imena na srpskom |
| 7 | `BOOTLOG SMP` | sva 24 procesora rade, kao i ranije |
| 8 | Štoperica od GRUB menija do radne površine | zapiši sekunde; cilj je ispod 5 s |
| 9 | Ponovo *text only* (korak 447) | Dijana levo u glavi ekrana sa jednim redom od nje; u Korenju su njene reči drugačije |

Isto kao lista: 1) GRUB posle 1 sekunde pokrene prvu stavku; 2) ↓ zaustavlja odbrojavanje; 3) *text only* pokazuje ime, red i dnevnik na Neo Silver prelivu; 4) `BOOTLOG time` pokazuje dva reda *Boot time*, pošalji brojeve; 5) sa Neo diskom, `SETENV SAVE look roots` i restart daju ekran Korenja; 6) `SETENV SAVE lang sr` daje red na srpskom; 7) `BOOTLOG SMP` i dalje pokazuje 24 procesora; 8) izmeri štopericom od GRUB-a do radne površine, cilj ispod 5 s; 9) *text only* pokazuje Dijanu sa redom od nje, u Korenju druge reči.

## 4m. Korenje: pozadine, Gramofon, Dijana Korenje (3. decembar 2026, koraci 382 do 384)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `SETENV look roots` (ili Win+L do Roots) | pozadina *Korenje*: palma ispred sunca na zalasku, koren ide nadole kao talasi; pločica Gramofon gore levo |
| 2 | Neo meni › *Pozadina · Backdrop*, tri puta | *Vinil*, *Sound system*, pa opet *Korenje*; Dijana kaže ime svake; stavka imenuje sledeću |
| 3 | Klik na ploču na Gramofonu | ručica prelazi na ploču, etiketa se vrti; *Svira · Plays*; Dijana klima u ritmu |
| 4 | Klik na 45, pa na 33 | etiketa se vrti brže, pa sporije |
| 5 | Ponovo klik na ploču | ručica se diže nazad; *Stoji · Stopped* |
| 6 | Pogledaj Dijanu i njenu glavu na Traci | crvena, zlatna i zelena kapa, okrugle naočare, slušalice |
| 7 | Win+L do Neo Srebro | Gramofon odlazi sa izgledom |
| 8 | Neo meni › *Gramofon · Gramophone* u Neo Srebru | Gramofon dolazi u bojama Neo Srebra i ostaje kad se izgled menja; ista stavka ga opet sklanja |
| 9 | Prevuci prozor preko pozadine na 1920 x 1080 | glatko kao preko prelaza boja (pozadina se crta jednom, pa samo kopira) |

Isto kao lista: 1) `SETENV look roots` pokazuje pozadinu Korenje i Gramofon; 2) Neo meni › Pozadina ide Vinil, Sound system, Korenje; 3) klik na ploču je pušta, Dijana klima; 4) 45 i 33 menjaju brzinu; 5) drugi klik diže ručicu; 6) Dijana nosi kapu, naočare i slušalice; 7) Neo Srebro sklanja Gramofon; 8) Neo meni › Gramofon ga pokazuje u svakom izgledu; 9) prozori se glatko vuku preko pozadine. Zvuka još nema.

## 4n. Posle Roots testa: Gramofon svuda, pločice se pomeraju (3. decembar 2026)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `SETENV look roots` na 1920 x 1080 | Gramofon u desnoj koloni, ispod Kalkulatora |
| 2 | Win+L do Neo Srebra, pa ICE | Gramofon ostaje, u bojama tog izgleda |
| 3 | Neo meni › *Gramofon* | nestaje; ponovo: vraća se |
| 4 | Prevuci Sat, Merač, Kalkulator ili Gramofon za traku sa naslovom | pločica prati miš i ostaje na desktopu, iznad Trake |
| 5 | Stavi pločicu ispod prozora, pa klikni na njen naslov gde ga prozor pokriva | klik dobija prozor, pločica se ne pomera |

Isto kao lista: 1) u Roots izgledu na 1920 x 1080 Gramofon je ispod Kalkulatora; 2) ostaje u Neo Srebru i ICE; 3) Neo meni › Gramofon ga sklanja i vraća; 4) svaka pločica se pomera za naslov i ostaje na desktopu; 5) prozor preko pločice dobija klik.

## 4o. Izbor izgleda, ICE 8, QL gedžeti, RESET i AVAIL (3. decembar 2026, koraci 148, 149 i 442)

| # | Uradi | Očekuj |
| --- | --- | --- |
| 1 | Neo DOS: `LOOKMENU`, pa `3` i Enter | radna površina postaje ICE 8 (plava površina, cijan trake naslova, žuta Traka); `Saved look=ice8 to ENVARC:` |
| 2 | Pogledaj traku naslova prozora u ICE 8 | četiri strelice levo, desno Esc sa krstićem na crvenom, zZ Sleep i dugme ekrana; oznaka ugla dole desno |
| 3 | Klik na Sleep, pa na dugme prozora na Traci | prozor ode na Traku i vrati se |
| 4 | Klik na mali RESET kvadrat na Traci (levo od Dijane), pa *Cancel* | QL prozor *RESET* sa Restart, Shut down, Cancel; Cancel ga zatvara |
| 5 | `LOOKMENU`, `A` i Enter, pa Neo meni › Ponovo pokreni | ekran podizanja u ICE bojama; Neo DOS prvo pita *Look for this start*; `2` daje ICE Look |
| 6 | `LOOKMENU`, `N`; Neo meni › *Izgled pri startu* | na sledećem startu nema pitanja; stavka menija otvara izbor u Neo DOS-u |
| 7 | `AVAIL`, pa `AVAIL FUN` | tabela sa VRAM, RAM i DISK (MiB), pa volumeni; red sa šalom. Pošalji sliku: red VRAM pokazuje koliko Arc B580 otvara procesoru (256 MiB bez Resizable BAR, više sa njim) |

Isto kao lista: 1) LOOKMENU 3 daje ICE 8 i čuva ga; 2) traka naslova ima QL gedžete; 3) Sleep šalje prozor na Traku; 4) RESET pita Restart, Shut down, Cancel; 5) sa A sledeći start prvo pita za izgled, na ICE ekranu podizanja; 6) N to gasi, a stavka Neo menija vraća izbor; 7) AVAIL pokazuje VRAM, RAM i DISK, AVAIL FUN šalu: pošalji sliku reda VRAM.
## 4p. Prvi koraci, pokazivač, dva siva izgleda i zvuk (3. decembar 2026, koraci 142 do 146)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pokreni ISO | prozor Dobrodošli pokazuje *Prvi koraci · First steps*, stranu 1 od 5 |
| 2 | *Dalje · Next* na svakoj strani, *Pokaži mi · Show me* na stranama 2, 3 i 4 | otvara se Neo meni; Neo DOS kuca `VER`; dolazi sledeći izgled |
| 3 | *Gotovo · Done* | Neo DOS pokazuje `TOUR DONE` i `Saved tour=done to ENVARC:` |
| 4 | Neo meni › *Prvi koraci*, i Pomoć › prvi red | obilazak se vraća |
| 5 | Pomeraj miš preko ICE desktopa, belih strana i Roots-a | pokazivač je svuda beo sa crnom ivicom |
| 6 | Win+L šest puta | Neo Srebro, ICE, ICE 8, Roots, Siva kancelarija (teget naslovne trake, 3D ivice), Čisto sivo |
| 7 | `SOUND` | HD Audio kontroler, kodek (Realtek na WRX80) i *Sound out: line out (rear green)* ili drugi pin (vidi 4ad) |
| 8 | Zvučnici ili slušalice u zadnji zeleni priključak, pa `SOUND TEST` | dva meka tona; javi koji priključak svira, ili da nijedan |
| 9 | `BOOTLOG sound` | ista dva reda Sound |

Isto kao lista: 1) obilazak se otvara na startu; 2) Dalje i Pokaži mi rade; 3) Gotovo ga čuva u ENVARC:; 4) Neo meni i Pomoć ga vraćaju; 5) pokazivač je beo sa crnom ivicom; 6) Win+L ide kroz šest izgleda; 7) SOUND kaže karticu, kodek i pin; 8) SOUND TEST pušta dva tona, javi koji priključak; 9) BOOTLOG sound ima redove.

## 4q. RAD: posle restarta (3. decembar 2026, RAD: nivo 3)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `WRITE ram:a.txt zdravo`, `COPY ram:a.txt rad:b.txt` | `Copied 6 bytes to rad:b.txt` |
| 2 | `RESTART` (ili Neo meni › *Restartuj*) | na ekranu, tik pre restarta: `RAD: kept 1 file (6 bytes) for the restart.` |
| 3 | Posle restarta, `DIR RAD:` i `TYPE rad:b.txt` | `b.txt` je tu i piše `zdravo` |
| 4 | `BOOTLOG rad` | `RAD: came back after the restart: 1 file, 6 bytes.`, ili red koji kaže zašto ne (oštećeno, ispod podataka boot loadera) |
| 5 | `SETENV SAVE look roots`, `RESTART` | boot ekran dolazi u Roots izgledu; Neo DOS kaže `ENVARC: 1 setting came back from RAD:` |
| 6 | `WRITE rad:s/startup-sequence echo Zdravo`, `RESTART` | na startu `Running RAD:s/startup-sequence` i `Zdravo` |
| 7 | Isključi PC iz struje, uključi ponovo, `DIR RAD:` | `RAD:` je prazan (gašenje ga ne čuva) |

Isto kao lista: 1) kopiraj fajl u RAD:; 2) RESTART kaže da je sačuvao fajl; 3) posle restarta fajl je tu; 4) BOOTLOG rad ima red, ili kaže zašto ne; 5) sačuvan izgled se vraća posle RESTART; 6) startup sequence sa RAD: se pokreće; 7) posle gašenja RAD: je prazan. Tačka 3 je pitanje: da li firmver WRX80 čuva RAM pri toplom resetu. Fotografija `BOOTLOG rad` u svakom slučaju, molim.

## 4r. Srpska ćirilica (3. decembar 2026, korak 374)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Levi Alt + Shift tri puta, gledaj polje na Traci | US, SR, СР, US |
| 2 | Na СР otkucaj `ECHO ` (komandu na US) pa `Здраво` | slova se vide kako kucaš, i na ekranu i posle Enter |
| 3 | `WRITE ram:a.txt Ја волим Србију`, pa `TYPE ram:a.txt` | ćirilični red, ne tačke |
| 4 | Klikni polje na Traci tri puta | US, SR, СР, US |
| 5 | Klikni na sat na Traci četiri puta | reči na radnoj površini idu engleski, srpski (latinica), srpski (ćirilica), pa opet oba; Dijana kaže svaki |
| 6 | Ostavi ćirilicu, Neo meni › Ponovo pokreni | posle restarta radna površina je opet na ćirilici (`Језик: српски, ћирилица` u Neo DOS-u) |
| 7 | Pritisni i pusti sam Win taster, dva puta | Neo meni se otvori, pa zatvori; Win+L i dalje menja izgled |
| 8 | I dalje na ćirilici, u Neo DOS-u: `HELP`, pa `TYPE nema.txt`, pa `SETENV lang sr` i opet `TYPE nema.txt` (korak 373) | pomoć na ćirilici, naredbe latinicom; `nema.txt: нема таквог фајла`, pa `nema.txt: nema takvog fajla` |

Isto kao lista: 1) Alt+Shift ide kroz US, SR i СР; 2) kucanje ćirilice prikazuje slova; 3) TYPE prikazuje ćirilični tekst; 4) polje na Traci ide kroz sva tri; 5) klik na sat menja jezik radne površine; 6) jezik ostaje posle restarta; 7) sam Win taster otvara i zatvara Neo meni; 8) Neo DOS odgovara ćirilicom i srpskom latinicom.

## 4s. Meni na desni klik (3. decembar 2026, korak 613)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Desni klik na prazan deo radne površine | mali meni kod pokazivača: Neo DOS, Izgled, Jezik, Pomoć, O sistemu |
| 2 | Izaberi *Jezik · Language* | jezik radne površine ide na sledeći, kao klik na sat |
| 3 | Desni klik na naslovnu traku Neo DOS-a, izaberi *Na Traku* | Neo DOS ode na svoje dugme na Traci |
| 4 | Desni klik na dugme Neo DOS na Traci, izaberi *Napred* | vraća se |
| 5 | Pritisni taster Menu (desno od desnog Win tastera), pa Shift+F10 | meni se otvara kod pokazivača; drugi pritisak ga zatvara |
| 6 | Desni klik unutar prozora Neo DOS-a | ništa se ne otvara (unutrašnjost pripada programu) |

Isto kao lista: 1) desni klik na radnu površinu otvara njen meni; 2) Jezik radi iz njega; 3) meni prozora ga šalje na Traku; 4) i vraća ga; 5) taster Menu i Shift+F10 ga otvaraju i zatvaraju; 6) unutar programa desni klik ostaje programu.

## 4t. Traka menija gore (3. decembar 2026, korak 614)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pogledaj vrh ekrana | traka sa Neo, Prozor, Izgled, Pomoć; desno ime prednjeg prozora |
| 2 | Klikni *Izgled*, pa *Jezik* | meni se spusti; jezik ide na sledeći |
| 3 | Drži desni taster na *Neo*, pređi desno do *Pomoć* i dole do *Prvi koraci*, pusti | meniji prate pokazivač; otvara se obilazak |
| 4 | Povuci prozor do vrha | naslovna traka staje ispod trake menija |
| 5 | *Izgled* › *Bez trake menija*, pa desni klik na radnu površinu › *Traka menija gore* | traka nestane, pa se vrati; oba se pamte posle restarta |

Isto kao lista: 1) traka menija je gore; 2) klik otvara meni i stavka radi; 3) držanje desnog tastera radi na Amiga način; 4) prozori ostaju ispod trake; 5) traka može da se isključi i uključi, i to se pamti.

## 4u. Izgled *Ја волим Србију* (4. decembar 2026, koraci 590 do 596, prvi deo)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `LOOKMENU`, pa `7` | krem prozori sa naslovnim trakama boje oraha i crveno-belim tkanim rubom, zelena površina; svaka reč na ćirilici |
| 2 | Pogledaj Neo DOS | odziv je `BOOT: Бре>`; odgovori na ćirilici |
| 3 | `RECNIK`, pa `RECNIK komsibut` | šaljiva reč sa značenjem, pa *комшибут* |
| 4 | `BRE` | kratak red kao *Ајде, бре!* |
| 5 | Otkucaj `ДИР` na СР rasporedu | isti spisak kao `DIR` |
| 6 | Win+L | opet Neo Srebro, radna površina na jeziku koji je imala |

Isto kao lista: 1) izgled sve prebacuje na ćirilicu; 2) Neo DOS ima odziv Бре>; 3) RECNIK daje šaljive reči; 4) BRE odgovara; 5) ćirilične naredbe rade; 6) izlazak iz izgleda vraća jezik.

## 4v. Pozadine, *Gozba* i Čika Bre (4. decembar 2026, koraci 592 i 593)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `SETENV look srbija` | Čika Bre na Traci levo od Dijane skida šajkaču tri sekunde; Dijana nosi crvenu maramu |
| 2 | Neo meni, stavka pozadine, koja nosi ime sledeće (tri puta) | Šumadija, Ručak u dvorištu, Vašar, pa opet Šumadija |
| 3 | `SETENV pozadina dvoriste`, pa `SETENV gozba jagnje` | dvorište sa stolom; jagnje na ražnju (prozore spusti na Traku da se vidi) |
| 4 | `SETENV gozba gibanica` | gibanica i proja umesto mesa |
| 5 | `SETENV cikabre ne`, pa `SETENV cikabre da` | Čika Bre ode, pa se vrati |

Isto kao lista: 1) Čika Bre pozdravlja, a Dijana ima maramu; 2) stavka Pozadina menja tri slike; 3) dvorište pokazuje izabranu gozbu; 4) gibanica za one koji ne jedu meso; 5) Čika Bre može da se odmori.

## 4w. Traka sa ražnjem i ekran pri pokretanju (4. decembar 2026, korak 594)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `SETENV SAVE look srbija`, pa `RESTART` | ekran pri pokretanju u boji oraha i zelenoj sa crveno-belim linijama; ispod imena jedno od „Полако, бре.”, „Само да проври кафа.”, „Стиже, стиже.”; Dijanine reči pored nje |
| 2 | `BOOTLOG` | `Boot screen: Ja volim Srbiju.` sa istim redom latinicom |
| 3 | Pogledaj Merač (prozore spusti na Traku) | trake CPU i RAM su ražanj sa žarom i malim prasetom |
| 4 | `SETENV SAVE look silver`, `RESTART` | uobičajeni Neo Silver ekran |

Isto kao lista: 1) izgled ima svoj ekran i redove pri pokretanju; 2) BOOTLOG ih pokazuje; 3) trake Merača su ražanj; 4) Silver vraća uobičajeni ekran.

## 4x. Tvoje reči i reč dana (4. decembar 2026, korak 596)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `RECNIK DODAJ zmajkafa = Kafa posle ponoći.` | `Dodato u rečnik: zmajkafa` (u ovom izgledu na ćirilici) |
| 2 | `RECNIK LISTA` | osam reči, pa *zmajkafa*, i *9 reči* |
| 3 | `RECNIK DANA` | jedna reč sa značenjem; danas uvek ista |
| 4 | `SETENV SAVE look srbija`, `RESTART` | Neo DOS počinje sa *Реч дана: ...* |
| 5 | `RECNIK zmajkafa` | tvoja reč, na ćirilici, i posle restarta |

Isto kao lista: 1) dodaješ reč; 2) lista je pokazuje; 3) reč dana ostaje ceo dan; 4) izgled pozdravlja sa njom; 5) tvoja reč ostaje posle restarta.

## 4y. Rečnik u traci menija (4. decembar 2026, korak 597)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Klikni *Pomoć* u traci menija gore | tri stavke: Pomoć, Prvi koraci, Rečnik (u ovom izgledu na ćirilici) |
| 2 | Klikni *Rečnik* | Neo DOS dolazi napred sa `RECNIK DANA` i rečju dana; Dijana kaže da reč čeka u Neo DOS-u |

Isto kao lista: 1) meni Pomoć ima Rečnik; 2) on pokazuje reč dana u Neo DOS-u.

## 4z. Frula, kucanje, truba i *Коло* (4. decembar 2026, korak 595)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `SOUND FRULA`, `SOUND KUCANJE`, `SOUND TRUBA` (PC sa HD Audio, zvučnici uključeni) | brza fraza frule, dva kucanja, kratak udarac trube |
| 2 | `SETENV SAVE look srbija`, `RESTART` | posle reči dana frula zasvira jednom |
| 3 | `SETENV kolo 30s`, pa ne diraj miš i tastaturu | posle 30 s igrači u kolu pod noćnim nebom; kolo se okreće |
| 4 | Pomeri miš | radna površina se odmah vraća |
| 5 | `SETENV SAVE zvuk off`, `SETENV SAVE kolo off` | nema frule na startu, nema Kola |

Isto kao lista: 1) tri nova zvuka; 2) frula na startu; 3) Kolo posle odmora koji izabereš; 4) miš ga prekida; 5) oba se mogu isključiti.

## 4aa. BENCH prema drugim mašinama (4. decembar 2026, koraci 419 do 421)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `BENCH` | deset memorijskih redova, pa tri reda procesora; svaki ima broj, brzinu kao `1.5x` (prema Pi 5) i reč |
| 2 | Pogledaj kraj | *Neo mark* prema QEMU, Pi 5, Zen 2 i Intel, i red *Verdict* |
| 3 | `BENCH SAVE` | `Saved DH0:bench-result.txt (... bytes, anonymous)` |
| 4 | `TYPE DH0:bench-result.txt` | procesor, jezgra, memorija i 13 rezultata; bez imena i serijskih brojeva |

Isto kao lista: 1) svaki test prema Pi 5 sa rečju; 2) jedna ocena za svaku mašinu; 3) BENCH SAVE piše fajl; 4) fajl je anoniman. **Molim pošalji fajl** (ili sliku): to postaje prvi izmereni red za tvoj računar.

## 4ab. Prozor Neo SysInfo (4. decembar 2026, korak 422)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `BENCH`, sačekaj presudu | prozor *Neo SysInfo* se otvori sam, sa tvojim procesorom gore |
| 2 | Pogledaj trake | *Ovaj PC* u boji, pa QEMU, Pi 5, Zen 2, Intel, svaka sa brojem kao `3.1x` |
| 3 | Zatvori ga, pa Neo › Neo SysInfo u traci menija | isti prozor se vraća bez novog BENCH-a |
| 4 | Pomoć › Pomoć, klik na red BENCH (korak 424) | BENCH radi u Neo DOS-u, pa se otvori prozor |

Isto kao lista: 1) prozor se otvara posle BENCH-a; 2) trake prema četiri mašine; 3) meni Neo ga vraća. **Slika prozora** na tvom računaru najviše pomaže.

## 4ac. BENCH STANDARD, za poređenje sa Linuxom (4. decembar 2026, korak 423)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `BENCH STANDARD` | šest ili sedam redova: cpu (1 nit i sve), pisanje i čitanje memorije, threads, fileio pisanje i čitanje, svaki sa brojem i Linux komandom |
| 2 | Ako na računaru ima i Linux: tamo `sysbench cpu run` | broj događaja u sekundi blizu Neo cpu reda (nekoliko procenata razlike) |

Isto kao lista: 1) svi redovi sa brojevima; 2) cpu red blizu Linuxovog. **Slika oba** kaže da li se Neo brojevima može verovati.

## 4ad. Popravke iz testa S-154 (4. decembar 2026)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pokreni ISO i gledaj GRUB meni | broji jednu sekundu i diže prvu stavku; treća stavka sada glasi *boot self-test (for developers; restarts after)* |
| 2 | `SOUND` | `Sound: HD Audio controller 1022:...` sa kodekom, na primer `codec 10ec:1220 (Realtek ALC1220)`, pa po jedan red `Sound out:` za svaki priključak: *line out (rear green)*, *headphones (front)*; možda još jedan red za HDMI kontroler Arc kartice, *not used* |
| 3 | Zvučnici u zadnji zeleni priključak i slušalice napred, pa `SOUND TEST` | dva meka tona; javi koji od ta dva svira (ili oba, ili nijedan) |
| 4 | `BOOTLOG sound` i `BOOTLOG SOUND` | isti redovi oba puta (mala ili velika slova nisu bitna) |
| 5 | `BOOTLOG rad` (odmah posle starta) | jedan red koji počinje sa `RAD:` |
| 6 | `WRITE ram:a.txt zdravo`, `COPY ram:a.txt rad:b.txt`, `RESTART`, pa `DIR RAD:` i `BOOTLOG rad` | ili se `b.txt` vratio, ili red *RAD: nothing came back: ... this PC clears its memory on a restart*; slikaj ga |
| 7 | Ctrl+Alt+Del (taster Del iznad strelica) | PC se restartuje; ako ne, Shift+Alt+Alt, pa `BOOTLOG keys` i slika redova *Keys: Ctrl+Alt+key* |
| 8 | Dupli klik na dugme prozora na Traci | prozor dođe napred i raširi se preko radne površine; drugi dupli klik ga vraća |

Isto kao lista: 1) GRUB sam diže prvu stavku; 2) SOUND nalazi Realtek kodek i navodi zadnji i prednji priključak; 3) SOUND TEST svira, javi gde; 4) BOOTLOG sound radi i malim i velikim slovima; 5) BOOTLOG rad uvek ima red; 6) posle RESTART-a RAD: se vraća ili dnevnik kaže zašto ne; 7) Ctrl+Alt+Del restartuje, ili BOOTLOG keys pokazuje šta Del šalje; 8) dupli klik na dugme na Traci radi kao na naslovnoj traci.

## 4ae. Dugme za jezik i datum (4. decembar 2026, korak 615)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pogledaj Traku levo od Dijane | malo dugme **S·E** |
| 2 | Klikni ga četiri puta | ENG, SRP, СРП, S·E: jezik radne površine se menja na svaki klik; Neo DOS ga čuva (`Sačuvano lang=...`) |
| 3 | Klikni sat na desnom kraju Trake | Dijana kaže dan, datum i vreme, na srpskom i engleskom |
| 4 | Gore Izgled › *Jezik · Language* | i odatle se jezik menja |

Isto kao lista: 1) jezik ima svoje dugme; 2) jedan klik po jeziku, Neo DOS ga pamti; 3) sat pokazuje datum; 4) i pull-down meni ima jezik.

## 4af. Ukrasi za oko, prvi deo (4. decembar 2026, koraci 425 do 428)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `EFFECTS` | *Effects: Calm*, *Card: 8086:e20b Intel Arc B580 (class 3 once its driver comes)*, *Class now: 0*, traka budžeta |
| 2 | Povuci Neo DOS za naslovnu traku do leve ivice ekrana, pusti | dok držiš, okvir pokazuje levu polovinu; prozor zauzme levu polovinu. Pa desna ivica, pa vrh (cela radna površina) |
| 3 | Brzo protresi miš levo-desno | prstenovi se skupljaju oko pokazivača |
| 4 | Spusti prozor na Traku (njegovo dugme), pa ga vrati | klizi u Traku i nazad, mekano na kraju |
| 5 | `EFFECTS CUSTOM`, `EFFECTS ADD copper`, `EFFECTS ADD ripple`, `EFFECTS ADD boing` | naslovne trake dobiju tanke trake boja; svaki klik ostavi krugove; posle minuta mira crveno-bela lopta skakuće gore desno i stane kad pomeriš miš |
| 6 | Win+E, pa opet Win+E | Dijana kaže *Isključeno*: ništa se ne pomera, nema okvira za snap; pa se profil vrati |
| 7 | Neo meni, prvi red *Efekti*, i Izgled › *Efekti* | svaki klik ide na sledeći profil: Isključeno, Mirno, Puno, Po meri |
| 8 | `EFFECTS LIST` | efekti sa profilom, klasom i cenom |

Isto kao lista: 1) EFFECTS navodi karticu i klasu 0; 2) snap levo, desno i gore radi sa okvirom; 3) protresanje nalazi pokazivač; 4) spuštanje na Traku klizi mekano; 5) dodaci Po meri rade; 6) Win+E gasi sve efekte i vraća ih; 7) meniji menjaju profil; 8) EFFECTS LIST ih objašnjava. Slika `EFFECTS` i jedna slika copper naslovnih traka, molim.

## 4ag. Ukrasi za oko, ostatak klase 0 (9. decembar 2026, korak 428)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pogledaj uglove prozora u Neo Silver, pa u ICE (Izgled › izgled) | mali zaobljeni uglovi u Neo Silver; kvadratni u ICE i Grey Office |
| 2 | Klikni taster Kalkulatora | taster se na trenutak utisne |
| 3 | `EFFECTS ADD kilim` | iza tastera Kalkulatora crveno-krem šara u duhu pirotskog ćilima; `EFFECTS REMOVE kilim` je skida |
| 4 | Ukucaj `HELP` u Neo DOS-u, pa okreni točkić miša nagore iznad njegovog prozora | tekst klizi nagore red po red, ne skače |
| 5 | Win+F na Neo DOS-u (sopstveni ekran), pa Win+M, pa opet Win+M | ekran klizi dole iza radne površine i vraća se gore, mekano na kraju |
| 6 | `EFFECTS OFF`, pa opet probaj 1 do 5 | kvadratni uglovi, nema utiskivanja, točkić skače po tri reda, ekran je odmah tu |

Isto kao lista: 1) zaobljeni uglovi prate izgled; 2) tasteri se utiskuju; 3) dodatak kilim crta iza tastera; 4) točkić klizi; 5) ekran programa klizi do radne površine i nazad; 6) Isključeno sve to gasi. Slika Kalkulatora sa ćilimom, molim.

## 4ah. Popravke iz testa ćirilice (9. decembar 2026, korak 374)

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Levi Alt + Shift dva puta (polje na Traci pokazuje СР) | u Neo DOS-u se pojave redovi `setenv save kbd sr`, pa `setenv save kbd cyr` i *Tastatura: СР* |
| 2 | Neo meni › Ponovo pokreni | na tvom PC-ju (WRX80, ECC memorija) `BOOTLOG rad` verovatno kaže *RAD: nothing came back*: memorija se briše pri restartu, pa ništa iz ENVARC: ne preživi dok Neo ne piše na USB fleš (koraci 526 do 531); slikaj taj red |
| 3 | Odmah posle starta: `SETENV kbd cyr` | polje na Traci je СР, kucanje je ćirilica (ovo ručno vraća raspored kad restart ne pamti) |
| 4 | Pokreni ISO i ne diraj ništa | GRUB posle jedne sekunde diže prvu stavku (Neo Boing Platinum OS), ne treću |
| 5 | Neo meni › Gramofon, pa klik na sat dok ne dođe ćirilica | naslov *Грамофон*, ispod *Стоји*, pa *Свира* kad klikneš ploču |

Isto kao lista: 1) Alt+Shift čuva raspored u ENVARC:kbd; 2) restart na tvom PC-ju još ne pamti (memorija se briše), BOOTLOG rad to kaže; 3) SETENV kbd cyr vraća ćirilicu ručno; 4) GRUB sam diže prvu stavku; 5) Gramofon piše ćirilicom.

## 4ai. Topli restart (kexec) i RAD: (10. decembar 2026, korak 616)

Tvoj PC briše memoriju kad ga BIOS restartuje, pa se Neo sada restartuje **bez BIOS-a**: skoči nazad u sebe i memorija ostaje. Ova lista kaže da li to radi na tvom WRX80.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | U Neo DOS-u: `write rad:proba.txt zdravo`, pa Neo meni › Ponovo pokreni | nema ASUS logoa ni GRUB menija: ekran ide pravo na Neo boot log i radni sto, mnogo brže nego pre |
| 2 | `type rad:proba.txt` | `zdravo` (RAD: se vratio) |
| 3 | `BOOTLOG warm` i `BOOTLOG rad` | *Warm start: Neo jumped back into itself without the BIOS (kexec)* i *RAD: came back after the restart: 1 file, 6 bytes*; slikaj |
| 4 | Miš, tastatura, `USB`, `SOUND TEST` posle toplog restarta | sve radi kao posle hladnog starta |
| 5 | Shift + levi Alt + desni Alt (meki reset) | isti topli restart; `type rad:proba.txt` i dalje kaže `zdravo` |
| 6 | Neo meni › **Ponovo (BIOS)** | ASUS logo i GRUB se vraćaju (običan restart); RAD: je posle toga na tvom PC-ju verovatno prazan |
| 7 | Neo DOS `RESTART FULL` | isto kao 6 |
| 8 | Samo ako 1 da crn ekran ili stoji duže od 30 sekundi: drži dugme za struju, pokreni ponovo i izaberi GRUB stavku **restart through the BIOS (if the warm restart freezes)** | sve kao pre ove promene; pošalji sliku zamrznutog ekrana |

Ako 1 zamrzne, pogledaj i u BIOS-u (ASUS WRX80 Creator, Advanced mode) i javi šta piše, bez menjanja: Advanced › AMD CBS › UMC Common Options › DDR4 Common Options › **Memory Clear**, **TSME** i **Data Scramble**; Boot › **Fast Boot**. Oni menjaju samo restart kroz BIOS, ne topli, ali nam kažu zašto se memorija briše.

Isto kao lista: 1) Restart bez ASUS logoa; 2) RAD: fajl se vraća; 3) BOOTLOG kaže topli start i RAD: se vratio; 4) miš, tasteri, USB i zvuk rade posle; 5) Shift+Alt+Alt radi isto; 6) Ponovo (BIOS) pokazuje logo; 7) RESTART FULL isto; 8) ako zamrzne: ugasi, GRUB stavka 4, slika.

## 4aj. Deset koraka i mreža (10. decembar 2026, koraci 597, 147, 438, 331, 333 do 336, 339, 340, 625)

Za WRX80: pre starta uključi mrežni kabl u jedan od LAN portova ploče.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Traka menija › Pomoć › Rečnik | prozor *Rečnik · Dictionary*: reč dana krupno, njeno značenje, ostalih sedam reči; i Neo DOS kaže reč dana |
| 2 | `SETENV look srbija`, pa `SETENV kraj dobar` | red je na ćirilici: *kraj = dobar у ENV: до рестарта (SETENV SAVE ... га чува)*; `ПОМОЋ` i `pomoć` oba daju pomoć |
| 3 | Prozor Neo DOS-a napred, pa traka menija › Prozor › *Pločica ili prozor* | prozor postaje mala pločica (pola veličine) sa imenom na tankoj traci; vuci je bilo gde; dupli klik je vraća u prozor |
| 4 | Traka menija › Izgled › *Izaberi izgled...*, pa klik na *ICE* | izgled se menja odmah, svaki prozor ostaje gde je bio; Neo DOS pokazuje `setenv save look ice`; posle restarta radni sto je u ICE (ako ENVARC: preživi na tvom PC-ju) |
| 5 | `SOUND` | novi red *Sound mode: Everyday ...; the best the converters share: ... kHz, ... bits*; za zadnji zeleni priključak i *plugged in* ili *nothing plugged in* |
| 6 | `SOUND STUDIO`, pa `SOUND TEST`, pa `SOUND EVERYDAY` | *Sound profile: Studio, 96 kHz, 24 bits* (ili šta tvoj Realtek prima), zvonce svira čisto u oba; slika redova |
| 7 | `GFX` | *Card: 8086:e20b Intel Arc B580 ...*, *Screen: 1920 x 1080 ...*, *Monitor: EDID not read yet ...* i **Xe display: pipe A runs 1920 x 1080 ...** (pročitano iz registara karte, ništa se ne upisuje); slika |
| 8 | `GFX MODES`, `GFX PROFILE`, `GFX PROFILE EFFICIENT` | modovi sa 1920 x 1080 označenim `*` i rezervni; opcije profila sa *greyed* i razlogom; Efficient smiruje efekte |
| 9 | `FSCHECK` | na tvom PC-ju (još nema Neo diska) *FSCHECK: no Neo disk*; to je zasad ispravno |
| 10 | `NET` | po jedan red za svaki mrežni čip ploče, sa PCI id-om; **slika molim**: trebaju nam id-ovi tvog LAN i Wi-Fi čipa (ASRock WRX80 Creator R2.0 koliko znamo ima Marvell AQtion 10 GbE i Intel Wi-Fi). Čip koji Neo još ne vozi kaže *found; its driver comes next* |
| 11 | Traka menija › Neo › *Mreža* i Izgled › *Ekran i karta* | Neo DOS dolazi napred i pokreće `NET` ili `GFX` |

Isto kao lista: 1) Pomoć › Rečnik otvara prozor rečnika; 2) SETENV red Neo DOS-a je na srpskom u izgledu; 3) Prozor › Pločica ili prozor pravi pločicu i nazad; 4) Izgled › Izaberi izgled menja odmah i čuva; 5) SOUND pokazuje mod i priključke; 6) SOUND STUDIO svira u najboljem modu; 7) GFX pokazuje kartu, ekran i Xe pipe; 8) GFX MODES i GFX PROFILE; 9) FSCHECK; 10) NET izlistava mrežne čipove (slika); 11) dve nove stavke menija.

## 4ak. USB stikovi, Windows particija, Neo Kit i Merač (11. decembar 2026, koraci 526, 527, 341, 343, 344, 625 drugi deo, 336 drugi deo, 298, 222, 443)

Ponesi USB stik formatiran u Windows-u (FAT32 ili exFAT, bez ičega što ti treba; Neo piše na njega). Mrežni kabl neka ostane uključen.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Uključi stik dok sto radi | Neo DOS kaže *Plugged in: USB port ... USB stick or disk (mass storage, Bulk-Only)*; `MOUNT` ga izlistava i `USB0:` je montiran (FAT32 ili exFAT) |
| 2 | `DIR USB0:` i `TYPE USB0:<neki tekst fajl>` | fajlovi sa stika sa dugim imenima; tekst |
| 3 | `COPY BOOT:README USB0:neo/readme.txt`, pa `DIR USB0:neo` | fascikla je napravljena, fajl je tu; posle na Windows-u fajl se otvara i *Scan and fix* ne nalazi ništa |
| 4 | `GRAB USB0` | slika ekrana ide pravo na stik (`USB0:grab-001.qoi`, QOI format; na Windows-u je otvori QOI pregledačem ili IrfanView-om) |
| 5 | `RECORD 5 USB0` | snimak od 5 sekundi na stiku |
| 6 | `DISMOUNT USB0:`, pa izvuci stik | *You can pull the stick out now.*, pa *USB stick pulled out.* |
| 7 | `MOUNT` | tvoji NVMe diskovi sa imenovanim particijama (NTFS za Windows, FAT za EFI ...), **`DH1:` = Windows particija, samo za čitanje**, red *NVMe: N I/O queues (one for each processor ...)* u `BOOTLOG`-u i red keša; **slika molim** |
| 8 | `DIR DH1:` i `COPY DH1:Windows/win.ini RAM:` (ili bilo koji tvoj mali fajl), pa `TYPE RAM:win.ini` | **ovo je obećanje iz koraka 344: fajl kopiran sa tvoje Windows particije.** Pisanje na `DH1:` se odbija (samo za čitanje, namerno) |
| 9 | `NET` | ako je LAN na ploči Intel I210/I211/I225/I226, sada radi: *link up, 1000 (ili 2500) Mb/s, address ...*; Marvell AQtion i dalje kaže da drajver sledi. Slika |
| 10 | `GFX EDID`, pa `GFX` | *Monitor: <ime tvog monitora>* pročitano preko kabla (HDMI ili DisplayPort), ili red koji kaže zašto ne; slika |
| 11 | Traka menija › Pomoć › *Neo Kit (lista)* | prozor sa karticama *Lista* i *O Kitu*; 100 000 redova; klikni naslove *Ime*, *Grad*, *KB* (drugi klik obrće); klikni red; strelice trake za listanje i točkić |
| 12 | `KIT` u Neo DOS-u | *Sorted by name in N ms ...*, *KIT: all good.* (na srpskom *Složeno po imenu za N ms*, *KIT: sve u redu.*); slika (vremena pokazuju brzinu Threadripper-a) |
| 13 | Pogledaj pločicu Merač (desno, ispod Sata) | novi redovi VRAM i DISK, i mala munja pored *Merač* koja raste kad je procesor zauzet (probaj `BENCH`); sa Izgled › Efekti › Isključeno stoji mirno |
| 14 | Traka menija › Neo › *Diskovi i stikovi* | Neo DOS dolazi napred i pokreće `MOUNT` |

Isto kao lista: 1) uključen stik se vidi kao USB0:; 2) DIR i TYPE na njemu; 3) COPY u novu fasciklu, čisto na Windows-u; 4) GRAB USB0; 5) RECORD 5 USB0; 6) DISMOUNT i izvlačenje; 7) MOUNT pokazuje diskove, DH1: i NVMe redove (slika); 8) kopiranje fajla sa Windows particije; 9) NET na Intel čipu; 10) GFX EDID; 11) Pomoć › Neo Kit; 12) KIT; 13) VRAM, DISK i munja na Meraču; 14) Neo › Diskovi i stikovi.

## 4fz. Pero kao mali Word (31. decembar 2026, runda 100)

Oko 25 minuta. Do sada probano samo u virtuelnoj mašini.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Otvori Neo meni, pa klikni na radnu površinu iznad njega; otvori ga opet i klikni još jednom na *Neo* | meni se zatvori, radna površina radi dalje (**ranije je ovde cela stala**); je li to zamrzavanje koje si viđao? |
| 2 | Programi › Pero, napiši dve rečenice, obeleži reč, izaberi font, veličinu, boju, marker, B, I, U | bela strana sa pravim slovima; reč se menja, oznaka ostaje |
| 3 | Dugme za sredinu, pa stil *Naslov*; na dnu liste stilova skup *Srbija*, pa *Klasično* | pasus se pomeri; ceo dokument se promeni odjednom |
| 4 | Napiši dugačak pasus, poravnaj obe ivice, vuci trouglove na lenjiru, klikni lenjir, pritisni Tab | ravne ivice, reči podeljene po srpskim pravilima; uvlaka i tabulator prate |
| 5 | Dugme za tabelu, 3 puta 3, kucaj uz Tab, vuci crtu između kolona, spoji dva polja | tabela je kakvu si napravio |
| 6 | Dugme za sliku, neka tvoja fotografija (`.jpg`), vuci ugao, stavi je desno | tekst ide pored nje; je li dovoljno brzo? |
| 7 | Dupli klik na vrh strane: zaglavlje `Škola \| \| {page}`, položeno, margine 2 | zaglavlje na svakoj strani, strana okrenuta |
| 8 | Ctrl i točkić; pa prozor preko celog ekrana (dupli klik na naslov prozora) | veće i manje kod pokazivača; oko strane se vidi siva podloga |
| 9 | Esc na belešci `.md` koja ima fontove | *Sačuvano kao … .odt*, a beleška je kakva je bila |
| 10 | Dugme **+**: *Dopis*, pa *Biografija*; jedan sačuvaj kao svoj šablon | pisma spremna za popunjavanje; tvoj je sledeći put na dnu liste |
| 11 | Izvoz › PDF, otvori PDF u Windows-u | ista strana, srpska slova, reč može da se traži |
| 12 | Izvoz › Word; otvori ga u Word-u ili LibreOffice-u, promeni tamo, vrati i otvori u Peru | fontovi, boje, tabela i slika su tu u oba smera; slika svega što se pomerilo |
| 13 | Otvori neki svoj stari Word dokument sa slikama (kopiju) | otvara se kao u Word-u, ili skoro; javi šta fali |
| 14 | Izvoz › Štampa: pogledaj pregled, napravi `.pcl` fajl | strane kao na ekranu; ako imaš LaserJet, kopiraj fajl na njega i javi šta je izašlo |
| 15 | Podešavanja › Jezik i tastatura: *Pero prikazuje*, *Pero: stilovi*, *Pero: lenjir* | sledeći dokument se tako otvara |
| 16 | `PERO BROJI`, `PERO FONTOVI`, F1 i F2 u prozoru, `UCI PERO` | brojevi, fontovi, pomoć, lekcija u pet koraka |

Isto kao lista: 1) Neo meni i klik pored njega; 2) slova; 3) stilovi; 4) pasus i lenjir; 5) tabela; 6) slika; 7) strana i zaglavlje; 8) uvećanje; 9) beleška koja postaje ODT; 10) šabloni; 11) PDF; 12) Word i nazad; 13) stari Word dokument; 14) štampa; 15) Podešavanja; 16) komande, pomoć, lekcija.

## 4gy. Hi Fi Sound Box sa modernim licem (1. januar 2027, runda 125)

Oko 15 minuta. Za sada probano samo u testovima i u virtuelnoj mašini. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Neo meni › Hi Fi Sound Box | jedan prozor, pet soba levo, recepti na Početku; dole pusti, vreme i jačina |
| 2 | Uvećaj ga na ceo ekran, pa povuci ugao | sve prati veličinu, slova ostaju oštra |
| 3 | *Pesme*: otkucaj deo imena bez š, č, ž | tvoja muzika sa svih diskova, nalazi dok kucaš |
| 4 | Pusti pesmu, pa Alt+2 do Alt+5 | muzika ide dalje dok menjaš sobe |
| 5 | Desni klik na pesmu › *Uredi*, ili je prevuci na *Uredi* | cela pesma kao talas, WAV za manje od sekunde |
| 6 | Pritisni na talas i povuci, Del, pa Ctrl+U | deo nestane, pa se vrati |
| 7 | Klikni efekat sa strane, pomeri klizač, *Bez njega* | promenu čuješ odmah, pa i zvuk bez nje |
| 8 | Alt+Q, *podkast*, Enter; pa Ctrl+S | jačina je podešena; nov WAV, stari fajl ostaje |
| 9 | Sa mikrofonom: *Snimaj*, par rečenica; pa *Uredi*, izaberi lošu reč, *Snimi opet* | tri sekunde starog zvuka, pa govoriš preko loše reči |
| 10 | *Prikaz › Podloga*, izaberi pesmu, pusti | muzika se stiša dok glas govori |
| 11 | *Pravi*: dva puta A, pa pusti primer | još dve trake, najviše 16 |
| 12 | Dugme za retro lice gore, dva puta | prednja strana hi-fi linije, pa opet moderno lice |
| 13 | Podešavanja › Zvuk | lice, radni prostor, gustina i početni ekran |

Isto kao lista: 1) jedan prozor; 2) svaka veličina; 3) pretraga; 4) muzika u svakoj sobi; 5) cela pesma u Uredi; 6) sečenje i poništavanje; 7) efekti; 8) Alt+Q i čuvanje; 9) snimanje i popravka; 10) podloga; 11) 16 traka; 12) retro lice; 13) Podešavanja.

## 4gx. Pero pomaže da nađeš, probaš i pokažeš; fontovi za svaki izgled (1. januar 2027, runda 124)

Oko 10 minuta. Za sada probano samo u testovima i u virtuelnoj mašini. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Neo meni › Pero | slike šablona i tvojih poslednjih dokumenata; N daje praznu stranu |
| 2 | U dokumentu sa naslovima: *Prikaz › Navigacija* (Ctrl+O), prevuci jedan naslov preko drugog | seli se celo poglavlje; Ctrl+U ga vraća |
| 3 | Obeleži nekoliko reči, otvori spisak fontova, idi pokazivačem naniže | reči se odmah menjaju; Esc ih ostavlja kakve su bile |
| 4 | Četkica na kartici *Početak*, pa obeleži druge reči | dobijaju isti izgled |
| 5 | Alt+Q, *margine*, Enter; opet Alt+Q, *font 14* | otvaraju se margine; tekst je 14 |
| 6 | *Prikaz › Slajdovi*, strelice, N, desni klik, Esc | svaki Naslov 1 je slajd; beleške; Dijana pokazuje |
| 7 | Win+L kroz nekoliko izgleda, pa *Programi › Fontovi* | slova se menjaju sa izgledom, i u Neo DOS-u; četiri mesta dole kažu koji je font |
| 8 | U *Fontovima* izaberi PT Sans i pritisni dugme u redu *Natpisi ikona* | menjaju se samo imena ispod ikona |
| 9 | Svoja slika na stolu, jedna svetla i jedna tamna | imena ispod ikona čitaju se na obe |
| 10 | Podešavanja › Izgled, druga strana: *Veličina teksta* na 4, pa na 5 | slova rastu; na 5 raste ceo sto |

Isto kao lista: 1) početni ekran; 2) preseli poglavlje; 3) vidi pre izbora; 4) četkica; 5) Alt+Q; 6) slajdovi; 7) fontovi izgleda; 8) font za ikone; 9) imena na slici; 10) veličina teksta.

## 4gw. Pero: lep slog, fontovi, grafikon (1. januar 2027, runda 123)

Oko 7 minuta. Za sada probano samo u testovima i u virtuelnoj mašini. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | U Peru ukucaj ćirilicom *град, потпис, Ђорђе*, pa kurziv, font PT Serif | г д п т u kurzivu izgledaju kao u srpskoj knjizi, ne kao u ruskoj |
| 2 | Nalepi emotikon iz Windows fajla | vidi se crno-beo emotikon, ne kvadratić |
| 3 | Otvori spisak fontova; klik na zvezdicu | fontovi su po grupama, omiljeni je na vrhu |
| 4 | Otvori Word fajl; *Fajl › Fontovi* | piše koji je font čime zamenjen i zašto |
| 5 | U Fioci dva puta klikni na neki .ttf, pa *Instaliraj* | font je na spisku u Peru, u grupi Moji |
| 6 | Napravi tabelu sa imenima i brojevima, stani u nju, *Umetanje › Grafikon*, izaberi *Pita*, *Gotovo* | pita je ispod tabele, u bojama izgleda |
| 7 | Dva puta klikni na pitu, promeni broj, izaberi *Trake*, *Gotovo* | grafikon se menja na istom mestu |
| 8 | Sačuvaj kao .docx i otvori u Word-u; izvezi PDF | grafikon se vidi i tamo |

Isto kao lista: 1) srpski kurziv; 2) emotikon; 3) zvezdica; 4) zamene fontova; 5) instaliraj font; 6) pita iz tabele; 7) promeni je; 8) Word i PDF.

## 4gv. Pero: bočni panel, mala traka, papir (1. januar 2027, runda 122)

Oko 7 minuta. Za sada probano samo u testovima i u virtuelnoj mašini. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | U Peru: *Prikaz › Panel* | panel se otvara desno, a strana se pomera |
| 2 | Obeleži pasus; u panelu menjaj boju, veličinu, prored, poravnanje | strana se menja na svaki klik, a reči ostaju obeležene |
| 3 | U panelu: *Strana* i *Stilovi* | papir, margine i stilovi se menjaju odmah; Ctrl+U vraća svaku izmenu |
| 4 | Obeleži reči mišem | mala traka stoji iznad njih; B i A+ rade; nestaje kad kucaš |
| 5 | Vuci klizač dole desno | strana raste i smanjuje se; zapiši ako je sporo |
| 6 | Raširi prozor na ceo ekran, sa tekstom od 3 strane ili više | strane stoje jedna pored druge; klik pogađa mesto na svakoj |
| 7 | Podešavanja › Korisnik i profili › *Pero: papir*: Krem, Noćni | papir se menja; slike zadržavaju boje; PDF ostaje beo |

Isto kao lista: 1) otvori panel; 2) menjaj pasus; 3) menjaj stranu; 4) probaj malu traku; 5) vuci klizač; 6) pogledaj strane jednu pored druge; 7) probaj krem i noćni.

## 4gu. Kartice u Peru (1. januar 2027, runda 121)

Oko 5 minuta. Za sada probano samo u testovima i u virtuelnoj mašini. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Otvori Pero; klikni *Umetanje*, *Strana*, *Pregled*, *Prikaz*, *Početak* | dugmad ispod kartica se menjaju, strana ne skače |
| 2 | Na *Početku*: obeleži reč, izaberi font, veličinu, B, boju | isto kao na staroj traci; liste se otvaraju ispod svog dugmeta |
| 3 | Klikni strelicu desno, pa neku karticu | dugmad se sklone i vrate |
| 4 | Dva puta desni klik na dugme | prvo kaže šta je, zatim je dugme i na kartici *Moje* |
| 5 | F6, strelica dole, strelice, Enter | svako dugme radi i bez miša |
| 6 | Podešavanja › Korisnik i profili › *Pero: dugmad*: Traka, Bez, Kartice | vraća se stara traka, zatim nema dugmadi, zatim kartice |
| 7 | Win+L na drugi izgled dok je Pero otvoreno | kartice uzimaju boje izgleda |

Isto kao lista: 1) prođi kroz kartice; 2) uredi reč; 3) skloni i vrati dugmad; 4) stavi dugme na Moje; 5) probaj F6; 6) probaj staru traku; 7) promeni izgled.

## 4gt. Glatka slova i prava masna (1. januar 2027, runda 120)

Oko 5 minuta. Za sada probano samo u testovima i u virtuelnoj mašini. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pogledaj menije, Traku i Podešavanja | glatka slova, ništa nije odsečeno niti prelazi ivicu |
| 2 | Podešavanja › Izgled › *Slova*: PT Sans, Inter, pa Neo 8x16, pa ono koje ti se sviđa | sve se menja odmah; zapiši koji se najbolje čita na tvom ekranu |
| 3 | *Veličina slova* 9, pa 12 | sve i dalje staje; zapiši gde ne staje |
| 4 | Programi › *Fontovi*; strelice, + i - | svaki font napisan sobom: obično, masno, koso i oboje |
| 5 | U Peru otvori Word fajl u Arialu ili Timesu sa masnim i kosim slovima | redovi se lome gde i u Wordu; masno je pravo masno |
| 6 | Izvezi ga kao PDF i otvori u Windowsu | izgleda isto |
| 7 | Win+L do izgleda Workbench, Spectrum ili Visok kontrast, pa nazad | tamo ostaju pikselska slova, zatim se vraćaju glatka |

Isto kao lista: 1) pogledaj okolo; 2) izaberi slova; 3) izaberi veličinu; 4) pogledaj fontove; 5) otvori Word fajl; 6) napravi PDF; 7) probaj stari izgled.

## 4gs. Pero: RTF i stari dokumenti (1. januar 2027, runda 119)

Oko 5 minuta. Do sada probano samo u testovima i u virtuelnoj mašini, a stari formati samo na uzorcima koje smo sami napravili, pa tvoj stari fajl vredi najviše. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | U Windows-u napravi u WordPad-u ili Word-u dokument sa naslovom, jakim rečima i tabelom, sačuvaj kao `.rtf` na stik; u Neu dupli klik | otvara se u Peru i izgleda isto |
| 2 | Promeni reč, Ctrl+S, pa ga opet otvori u Windows-u | promena je tu, ostalo je kakvo je bilo |
| 3 | Podešavanja › Korisnik i profili › *Formati dokumenata* | spisak; Enter isključuje i uključuje RTF |
| 4 | Ako imaš star fajl (QL Quill, WordStar, Amiga, YUSCII): dupli klik | reči, naslovi i jaka slova su tu; dole desno piše *original ostaje kakav je, ovo je novi ODT* |
| 5 | `FILTERS TEST <taj fajl>` | ime formata i prvi redovi; ako nešto nije dobro, zapiši šta piše |
| 6 | `FONTS`, pa promeni font u Peru | svi fontovi su tu i otvaraju se brzo (spakovani su na nov način) |

Isto kao lista: 1) otvori RTF; 2) promeni i sačuvaj; 3) pogledaj formate; 4) otvori star fajl; 5) pitaj šta ga čita; 6) pogledaj fontove.

## 4gr. Pero: makroi (1. januar 2027, runda 118)

Oko 5 minuta. Do sada probano samo u testovima i u virtuelnoj mašini. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | U Peru F9, 8, Enter na *Snimi nov makro* | gore desno crveno *REC* |
| 2 | Ukucaj svoje ime, Enter, pa F9, L i *Naslov 1*, pa ukucaj `Dnevnik` | piše se kao i inače |
| 3 | Klikni *REC*, ukucaj `dnevnik`, Enter | *Sačuvano* |
| 4 | T, pa Ctrl+D; Esc | taster stoji pored imena |
| 5 | U novom redu pritisni Ctrl+D | sve se ponovi, naslov je naslov |
| 6 | U Neo DOS-u `QUILL MACRO SHOW dnevnik` | čitljiv program sa `ADDRESS QUILL` |

Isto kao lista: 1) počni snimak; 2) radi; 3) završi; 4) daj taster; 5) pusti; 6) pogledaj program.

## 4gq. Pero: režim pisanja (1. januar 2027, runda 117)

Oko 5 minuta. Do sada probano samo u testovima i u virtuelnoj mašini. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Otvori duži dokument u Peru, pritisni F11 | strana preko celog ekrana, ostali pasusi blede, dole jedan tih red |
| 2 | Idi strelicom dole, pa kucaj | red koji pišeš ostaje u sredini ekrana, bez seckanja |
| 3 | Klikni dole na *zvuk* i kucaj | tih zvuk pisaće mašine, drugačiji na Enter |
| 4 | Klikni na *papir* dvaput | krem, pa noć: tamna strana, svetla slova, slike skoro iste |
| 5 | Klikni na *reči danas* | cilj 250, pa 500; broj raste dok kucaš |
| 6 | F11, pa opet F11 i Esc | svaki put prozor kakav je bio, dokument ostaje otvoren |

Isto kao lista: 1) F11; 2) red u sredini; 3) zvuk; 4) papir; 5) cilj; 6) nazad u prozor.

## 4gp. Pero: fraze i sinonimi (1. januar 2027, runda 116)

Oko 5 minuta. Do sada probano samo u testovima i u virtuelnoj mašini. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | U dokumentu ukucaj `;;danas` i razmak | današnji datum |
| 2 | Napiši svoje ime i telefon, obeleži ih, F9, 5, ukucaj `potpis`, Enter, Esc | *Sačuvano* |
| 3 | U novom redu ukucaj `;;potpis` i razmak | tvoje ime i telefon |
| 4 | F9, 5; strelice; Enter | ubacuje se izabrana fraza |
| 5 | Ukucaj `a quick walk`; desni klik na *quick* › *Sinonimi (engleski)…*; klikni *speedy* | *a speedy walk* |
| 6 | Isto na srpskoj reči | *Nema sinonima za ovu reč*, ili je red siv |

Isto kao lista: 1) datum; 2) sačuvaj frazu; 3) pozovi je; 4) izaberi iz liste; 5) sinonim; 6) reč bez sinonima.

## 4go. Pero: brzi ispravljač (1. januar 2027, runda 115)

Oko 5 minuta. Do sada probano samo u testovima i u virtuelnoj mašini. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Otvori dokument i ukucaj `Kaže "zdravo" -- dobro...` i razmak | srpski navodnici, crta, tri tačke; poruka na dnu kaže šta je promenjeno |
| 2 | Ukucaj `nebi`, razmak, pa Ctrl+U | *ne bi*, a posle Ctrl+U opet *nebi* |
| 3 | Ukucaj `Kraj. onda` | *Kraj. Onda* |
| 4 | F9, U; klikni *Crte*; × ; ukucaj `a -- b` | dve crtice ostaju |
| 5 | F9, U; ukucaj `npm na primer`, Enter; Esc; ukucaj `npm` i razmak | *na primer* |
| 6 | Prefs › Jezik i tastatura › *Pero: brzi ispravljač* › Isključen, otvori Pero ponovo | ništa se ne ispravlja |

Isto kao lista: 1) navodnici, crta, tačke; 2) poništi jednu ispravku; 3) veliko slovo; 4) isključi pravilo; 5) svoj par; 6) Prefs.

## 4gn. Pero: komandna linija i tvoji tasteri (1. januar 2027, runda 114)

Oko 10 minuta. Do sada probano samo u testovima i u virtuelnoj mašini. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Otvori dokument prvi put | red na dnu: *Koje tastere znaš?*; pisati možeš i pored njega |
| 2 | F9, pa strelice | 24 komande, red ispod kaže šta svaka radi |
| 3 | F9, T; ukucaj reč, Enter | nalazi reč |
| 4 | F9, C, pa 2 | Word svetli, lista pokazuje tastere iz Worda |
| 5 | Esc; obeleži reč, Ctrl+U, Ctrl+E, Alt+Backspace | podvučeno, na sredini, pa poslednje poništeno |
| 6 | F9, C, 3; Esc; F6, Shift+F7, Alt+F3 | WordPerfect: podebljano, štampa, oznake |
| 7 | F9, C, 4; Esc; F3, F2 | QL Quill: komande, pa bez reda sa objašnjenjem |
| 8 | F9, C; red *Fusnota*, Enter, Ctrl+D; Esc; Ctrl+D | fusnota; u redu piše *(tvoj)* |
| 9 | Desni klik u najmanjem prozoru | vidi se ceo meni, poslednje je *Podešavanja ovog programa* |

Isto kao lista: 1) pitanje; 2) F9; 3) traži; 4) izaberi Word; 5) probaj njegove tastere; 6) WordPerfect; 7) QL; 8) svoj taster; 9) meni na desni klik.

## 4gm. Pero: oznake ispod strane (1. januar 2027, runda 113)

Oko 10 minuta. Do sada probano samo u testovima i u virtuelnoj mašini. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Otvori Word fajl sa naslovom, podebljanim i bojama; Alt+F3 | traka ispod strane, obojena oznaka za svaki format |
| 2 | Klikni oznaku *Podebljano*, pritisni Delete | reči ostaju i nisu više podebljane; nema nijedne od dve oznake |
| 3 | Ctrl+U | opet podebljano |
| 4 | Klikni *Veličina …* ili *Boja*, pa još jednom | otvara se lista; izbor menja samo te reči |
| 5 | Strelice levo, desno, gore, dole; Enter na *Sredina* | tamna oznaka se pomera i strana je prati; otvara se obrazac za pasus |
| 6 | Esc, pa piši | opet pišeš u tekstu, traka prati kursor |
| 7 | Zatvori sa × ili Alt+F3, otvori fajl ponovo | traka ostaje zatvorena |
| 8 | Prefs › Jezik i tastatura › *Pero: oznake ispod* › Uključeno, otvori Pero | traka je odmah tu |
| 9 | Markdown fajl sa linkom, bez naših slova | slova ostaju latinična |

Isto kao lista: 1) Alt+F3 na Word fajlu; 2) skini podebljano; 3) poništi; 4) promeni veličinu ili boju; 5) strelice i Enter; 6) nazad na pisanje; 7) zatvori; 8) Prefs; 9) Markdown sa linkom.

## 4gl. Pero: veliki dokumenti (31. decembar 2026, runda 112)

Oko 10 minuta. Do sada probano samo u testovima i u virtuelnoj mašini. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `QUILL STATS` | knjiga od oko 300 strana; poslednji red: *Otvaranje: … ms u granici 1000 ms* |
| 2 | Otvori dvoklikom svoj najduži Word fajl (50 strana ili više) | otvara se odmah, broj strana dole je tačan |
| 3 | Ctrl+End, napiši red, Ctrl+Home, napiši reč | slova se pojavljuju brzo kao u kratkoj belešci |
| 4 | Ctrl+A, Ctrl+B, pa Ctrl+U | sve podebljano, pa kako je bilo; kursor je opet na svom mestu |
| 5 | Ctrl+A, Delete, pa Ctrl+U | prazna strana, pa ceo tekst nazad |
| 6 | Desni klik › *Svojstva…* | strane, reči, znakovi, veličina i koliko je trajalo otvaranje |
| 7 | Ctrl+S, zatvori, otvori isti fajl na Windows-u u Word-u ili LibreOffice-u | sve je tu, i naslovi |
| 8 | Izvoz › PDF, otvori ga na Windows-u | strana koliko i u Peru |
| 9 | F1, red o tasterima Home i End | tu su Ctrl+Home i Ctrl+End |

Isto kao lista: 1) probna knjiga; 2) tvoj najduži Word fajl; 3) pisanje na kraju i na početku; 4) sve podebljano i nazad; 5) obriši sve i vrati; 6) Svojstva; 7) nazad u Word; 8) PDF; 9) pomoć.

Napiši brojeve iz reda 1 i koliko strana ima tvoj fajl.

## 4gk. Arena 22: zidovi, kolonada, burad i olupine (31. decembar 2026, runda 111)

Oko 15 minuta. Do sada probano samo u testovima i u virtuelnoj mašini. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `ARENA22`, gađaj jedno mesto zadnjeg zida | pukotine, pa rupa kroz koju se vidi, pa taj deo pada; kroz otvor možeš da prođeš |
| 2 | Gađaj stub pored reke | škripi i trese se, pa pada, a sa njim i krov; ako si ispod, gurne te u stranu, ne povredi te |
| 3 | Pređi preko gomile, pa se sakrij iza nje | penješ se i silaziš; niski hici staju na njoj |
| 4 | Pogledaj gore, u kule iza zadnjeg zida, i pucaj | prozori se gase jedan po jedan, staklo pada |
| 5 | Priđi buretu, odmakni se, pogodi ga | krug pokazuje dokle doseže; droidi u njemu padaju, a drugo bure u krugu gori i ono |
| 6 | Runda 3: obori *Oklopnika* | olupina se dimi, zaustavlja hice i možeš da je guraš |
| 7 | Sruši zid pored reke i baci droida tamo (talas, bure) | pada u Savu uz pljusak |
| 8 | Skreni naglo u punoj brzini | robot malo proklizava; Podešavanja › Uređaji › *proklizavanje* isključeno: ne proklizava |
| 9 | Pobedi u rundi | sledeća počinje sa svim popravljenim; *popravka između rundi* isključena: ostaje srušeno |
| 10 | Podešavanja › Uređaji › *Arena 22: ruši se* | *Samo predmeti*: zidovi i stubovi ostaju celi |

Napiši da li igra ostaje glatka kad se mnogo toga ruši odjednom i da li proklizavanje pomaže ili smeta.

## 4gj. Arena 22: četiri nova droida i tri nova oružja (31. decembar 2026, runda 110)

Oko 15 minuta. Do sada probano samo u testovima i u QEMU. **Zapiši BitLocker ključ za oporavak pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `ARENA22`, runda 1 | roj malih zelenih *Osa* pored Bumbara; kartica prvi put kaže ko su |
| 2 | Pobedi i pogledaj vrh ekrana nadogradnje | *Novo: Sačmara*; T daje pet sekundi sa njom protiv tri droida koji stoje, pa se kartice vraćaju kakve su bile |
| 3 | Runda 2: gađaj *Kornjaču* spreda, pa je obiđi | štit odbija hice uz jasan zvuk; otpozadi pada posle tri pogotka |
| 4 | Sačekaj na mestu gde pod puca, a drugi put se skloni | *Krtica* tu izlazi i baca te; drugi put promaši |
| 5 | Runda 3: pogledaj zidove | *Pauci* hodaju po njima i bacaju mine; mina treperi i pišti, a pogođena puca |
| 6 | Točkić miša, pa 1 do 5 | oružje se menja; njegovo ime i mesto svetle iznad kokpita |
| 7 | 4, drži taster na više droida, pa pusti | crvene zagrade na najviše tri; rakete lete do njih, i do Kornjače spreda |
| 8 | 5, drži na Oklopniku, i kroz staklo pored reke | stalan zrak; brzo se greje i stane; staklo ostaje celo |
| 9 | Podešavanja › Uređaji › *Arena 22*: koliko droida, jedna vrsta isključena, desni taster | sledeća runda je takva |
| 10 | Pobedi u rundi dok i dalje pucaš i mrdaš mišem | ekran za nadogradnju čeka; tasteri i miš odmah rade u njemu |
| 11 | Podešavanja › Izgled, Zvuk, Korisnik: točkić ili dugmad *< 1 / 3 >* | svi redovi stanu u prozor, deo po deo |

Napiši za svakog novog droida i oružje: prelako, taman ili preteško.

## 4gi. Arena 22: ekran nadogradnje čeka, i svaki droid ima svoj zvuk (31. decembar 2026, runda 109)

Oko 10 minuta. Do sada probano samo u testovima i u QEMU, gde zvuk može da se izmeri, ali ne i da se oceni sluhom. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `ARENA22`, dobij rundu 1 dok držiš taster za paljbu | ekran nadogradnje ostaje; ništa se ne izabere samo |
| 2 | Klikni jednu karticu, pa drugu | klik samo označava; ime, šta radi, promena u brojevima, Dijanin savet ispod |
| 3 | R jednom, pa opet R | tri druge kartice; drugi put piše *iskorišćeno danas* |
| 4 | *Sledeća runda* ili Enter | počinje runda 2; na sledećem ekranu *Tvoj robot* pokazuje šta si uzeo |
| 5 | `ARENA22 NADOGRADNJA SVE`, igraj ponovo | svih dvanaest kartica; strelice, 1 do 9 ili klik označavaju |
| 6 | Slušaj u rundi 2 i 3 | Bumbar zuji, Stršljenu lupaju elise, Oklopnik tutnji, svako sa svoje strane; tri kratka tona pre rakete, zvuk koji raste pre nego što Oklopnik puca |
| 7 | Razbij staklo, barijeru, kontejner, lampu | četiri različita zvuka |
| 8 | C u rundi | *Zvuk na ekranu*: ime i strelica ka strani sa koje dolazi |
| 9 | `ZVUKIGRE RETRO`, `ZVUKIGRE PUSTI LOCK`, pa `ZVUKIGRE MODERN` | isti zvuk kao iz starog čipa, pa čist |
| 10 | Podešavanja › Korisnik › *Igre: droidi* i tri ispod | svaki klizač menja samo svoju grupu |

Napiši koji zvuk je preglasan, pretih ili neprijatan: to test ne može da kaže.

## 4gh. Arc B580 prikazuje cele slike: prva proba (31. decembar 2026, runda 108)

Oko 3 minuta, na računaru sa Arc B580. Do sada probano samo na zamišljenoj kartici u testovima, zato **prvo sačuvaj ono na čemu radiš**. **Zapiši BitLocker ključ pre testa.** Neo sam vraća karticu posle pet sekundi; ako slika posle toga nije dobra, drži Shift+Alt+Alt dve sekunde, a ako ni to ne pomogne, dugme Reset.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `GFX MODE` | izlaz, veličina i izmereni Hz (slika) |
| 2 | `GFX FLIP` | šta proba radi; još se ništa ne dešava |
| 3 | `GFX FLIP GO`, gledaj beli stub | 2 sekunde može da se lomi u stepenike, pa 3 sekunde sa pravim ivicama; sto je opet tu; slika svih redova |
| 4 | Još jednom | isto |
| 5 | Pomeraj prozore, igraj Arenu 22 minut | sve kao pre |

Ako piše *Neo nije dirao karticu*, razlog stoji pored: slika tog reda je dovoljna.

## 4gg. BIOS iz menija i Word dokumenti sa fleša (31. decembar 2026, runda 107)

Oko 5 minuta. Ono što si javio za S-188. Do sada probano samo u virtuelnoj mašini. **Zapiši BitLocker ključ pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Fleš sa Word dokumentima; dvoklik na fleš na stolu, pa na `.docx` sa razmacima u imenu | Pero ga otvara, sa tekstom |
| 2 | Pero › *Otvori* (F3) | prozor sa svim diskovima levo; klikni fleš, fasciklu, dokument: otvara se |
| 3 | Pero › *Kao…* (F4), klikni fleš, upiši ime, Enter | dokument je na flešu; Windows ga otvara |
| 4 | Opet F4 sa istim imenom | crveni red kaže da već postoji; još jedan Enter ga zamenjuje |
| 5 | Stari `.doc`, dvoklik | Pero kaže da ga još ne čita i šta da uradiš |
| 6 | Meni Programi › *Pero: otvori dokument…* | isti prozor kao u 2 |
| 7 | Neo › Pokretanje računara › *Otvori BIOS podešavanja (restart)* | računar se pokreće pravo u ASRock podešavanja; ako ne, pošalji sliku onoga što je Neo rekao pre restarta |
| 8 | U Neo meniju za start, *UEFI podešavanja firmvera (BIOS)* | isto; javi da li radi 7 ili 8, ili oba |

## 4gf. Bluetooth slušalice i fajlovi sa telefona (31. decembar 2026, runda 106)

Oko 10 minuta, kad 4ge radi (adapter mora da bude uključen). Do sada probano samo u virtuelnoj mašini. **Pre testa zapiši svoj BitLocker ključ za oporavak.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Drži taster za uparivanje na slušalicama; S u prozoru *Bluetooth*, Enter na njima | *povezan*; zvuci Neo-a se čuju u njima |
| 2 | Pusti pesmu u Hi Fi Sound Box-u na nekoliko minuta, pomeraj prozore za to vreme | ravan zvuk, bez prekida i krčanja |
| 3 | Taster za pauzu na slušalicama, dvaput | muzika stane i nastavi |
| 4 | U u prozoru, dvaput | zvuk ode na tvoje zvučnike i vrati se |
| 5 | Pusti film ili Arenu 22 sa njima | reci koliko zvuk kasni |
| 6 | Ugasi slušalice dok muzika svira | zvuk prelazi na karticu, ništa se ne zamrzava |
| 7 | Upari Android telefon; isti broj na oba, Y | *telefon*, *povezan* |
| 8 | Na njemu: Podeli › Bluetooth › Neo, jedna fotografija | BT na Traci postaje narandžast; klik, Y, teku procenti; R otvara fasciklu sa fotografijom; ona se otvara |
| 9 | Još jednom, N | telefon kaže da je odbijeno |
| 10 | T, izaberi sliku, Enter; prihvati na telefonu | slika je na telefonu |

## 4ge. Bluetooth miševi i tastature (31. decembar 2026, runda 105)

Oko 10 minuta, sa jednim Bluetooth mišem ili tastaturom. Do sada probano samo u virtuelnoj mašini. **Pre testa zapiši svoj BitLocker ključ za oporavak.** Neka ti je žična tastatura pri ruci.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `USB` | red sa *Bluetooth adapter* i njegovim brojem (tvoj bi trebalo da bude 8087:0032 ili 8087:0029); pošalji sliku |
| 2 | Kopiraj `ibt-0041-0041.sfi` (ili fajl koji prozor navede) na USB stik; `BLUETOOTH`, pritisni W | fajl ide u `DH0:devs/firmware/`, teku procenti, pa *Bluetooth radi*; ako ne, slika tog reda |
| 3 | Drži taster za uparivanje na mišu, u prozoru pritisni S | za desetak sekundi pojavi se ime, *miš* i crtice |
| 4 | Enter na njemu | *Povezano*; pokazivač se pomera, tasteri i točkić rade |
| 5 | Isto sa tastaturom; na njoj otkucaj prikazan broj, pa Enter na njoj | *Povezano*; kuca u Neo DOS-u, sa č, ć, š, ž i đ na srpskom rasporedu |
| 6 | Ugasi miš, sačekaj deset sekundi, upali ga | javi se sam za nekoliko sekundi |
| 7 | Restartuj Neo | oba se jave sama, bez broja |
| 8 | O u prozoru, pa restart; opet O | Bluetooth ostaje isključen posle restarta, a posle O opet radi |
| 9 | F na mišu | nema ga na spisku i ne vraća se dok ga opet ne upariš |

Uređaj uparen sa Neo-om treba ponovo upariti u Windows-u ako pamti samo jedan računar.

## 4gd. Kofer, slika na stolu, kamera i stara pisma (31. decembar 2026, runda 104)

Oko 15 minuta. Do sada probano samo u virtuelnoj mašini, sa zamišljenom kamerom i probnim Windows podacima; na pravom Windows-u i pravoj kameri još ne. **Zapiši BitLocker ključ za oporavak pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Neo meni › *Dolazim sa…* (ili `KOFER`), ubaci USB stik, pritisni S | na stiku je fascikla `NEO-SUITCASE` sa `Pack.cmd` i `pack.ps1` |
| 2 | Na Windows-u dupli klik na `Pack.cmd` sa stika; na oba pitanja Enter (ne) | skript kaže šta je spakovao; ako Windows prikaže upozorenje, javi tačan tekst |
| 3 | Stik nazad u Neo, `KOFER`, F; pročitaj tabelu *kako je bilo, kako je u Neo-u* | brojevi odgovaraju tvom Windows-u; ništa se još nije promenilo |
| 4 | Enter | slika sa Windows-a je na stolu, miš i tasteri su kao na Windows-u; pošalji sliku |
| 5 | U | sve je kako je bilo pre Entera |
| 6 | Podešavanja › Izgled: *Sati* 12 i 24, *Slika na stolu* Cela i Bez; restart sa slikom | menja se odmah; slika ostaje posle restarta |
| 7 | Prebaci tastaturu na ćirilicu i otkucaj `дир` u Neo DOS-u | radi kao `dir` |
| 8 | Ako imaš USB kameru: Win+Shift+C, dozvoli, Razmak, pa 2 i Razmak dvaput | slika i film u `DH0:Documents/Snaps/`; crvena tačka pored sata dok kamera radi |
| 9 | Snaps: 3 (stop-motion), nekoliko kadrova, S; pa 5 (sveska) i list papira | mali film; list izlazi prav i beo |
| 10 | Ako imaš stari tekst ili titl sa pokvarenim č i ć: `STARAPISMA`, pročitaj uzorak, Enter | slova su dobra, stari fajl ostaje kao `.old` |

## 4gc. Pun zvuk, FLAC, OGG i Opus (31. decembar 2026, runda 103)

Oko 10 minuta. Do sada probano samo u virtuelnoj mašini. Kopiraj nekoliko svojih pesama u `DH0:Music/`: jedan FLAC, jedan MP3, i OGG ili Opus ako imaš.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `SOUNDBOX`, pusti MP3 koji dobro poznaješ, na svojim 2.0 zvučnicima | stereo, jasni visoki tonovi, bas na vuferu; bez krčanja i prekida |
| 2 | Pročitaj sivi red ispod trake | brzina fajla i šta kartica svira, na primer *44,1 kHz, 16 bita; kartica svira 44,1 kHz*; pošalji sliku |
| 3 | Pusti FLAC, najbolje od 24 bita i 96 kHz | svira; red kaže 24 bita i 96 kHz, ili da kartica svira 48 |
| 4 | Strelica levo i desno nekoliko puta, pa Razmak dvaput | 5 sekundi nazad i napred, pauza i dalje, bez pucketanja |
| 5 | Q tri puta | Štednja (tuplji zvuk, mono), Tačan, Pun; muzika ide dalje |
| 6 | Dok muzika svira otvaraj i zatvaraj prozore i prevlači jedan | muzika ne staje i ne krči; zvuci sistema se čuju preko nje |
| 7 | Dupli klik na pesmu u Fioci | Sound Box se otvara i pušta je |
| 8 | Ako imaš ceo album u jednom FLAC fajlu sa cue spiskom unutra | njegove pesme su u spisku, sa brojem |

## 4gb. Tasteri, miš, boje i slova za svakoga (31. decembar 2026, runda 102)

Oko 10 minuta. Do sada probano samo u virtuelnoj mašini.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Drži jedno slovo u Peru ili Neo DOS-u na svojoj USB tastaturi | ponavlja se posle oko pola sekunde |
| 2 | Alati › *Tastatura i miš…* (ili `RUKE`): promeni *Brzina pokazivača* i brzinu duplog klika, probaj u dva polja dole, F1, pa Esc | promena se oseti odmah i ostaje posle restarta; F8 vraća sve |
| 3 | U istom prozoru uključi miš sa brojčane tastature, pa 4, 6, 8, 2 i 5 na brojčanom delu | pokazivač se pomera, 5 je klik; isključi ponovo |
| 4 | Podešavanja › Pristupačnost › *Boje za tvoje oko* › *Zelena slabija*, pa *Boje menjaju i slike i filmove* | prvo se menjaju samo dugmad i grafikoni, pa ceo ekran; *Kakve jesu* vraća stare boje |
| 5 | Podešavanja › Pristupačnost › *Čitljiviji font* | slova se odmah menjaju u svakom otvorenom programu; reci koji ti se više sviđa |
| 6 | Brzi panel (Win+A) › *Tastatura na ekranu*; otkucaj *hvala* u Peru samo mišem, iskoristi predloženu reč | slova idu u Pero; taster SR prebacuje na ćirilicu i nazad |
| 7 | `OSK DWELL 900`, zadrži pokazivač na tasteru bez klika | taster se otkuca sam posle oko sekunde; `OSK DWELL OFF`, `OSK OFF` |

## 4ga. Anti freeze: radna površina se sama vraća (31. decembar 2026, runda 101)

Oko 5 minuta. Do sada probano samo u virtuelnoj mašini.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | U Neo DOS-u `ZASTOJ PROBA` | ekran trepne, radna površina se vrati istog izgleda, Neo DOS kaže da je pokrenuta ponovo |
| 2 | `ZASTOJ PROBA STOJI`, pa odmah otvori belešku: `PERO OTVORI RAM:proba.md` (napravi je pre toga sa `PERO NOVO RAM:proba.md`) | sve stoji oko 10 sekundi, crvena kutija, pa se radna površina vrati, a Pero je otvoreno i možeš da kucaš dalje |
| 3 | `ZASTOJ` | razlog, vreme i koji je to put od starta |
| 4 | Radi normalno pola sata: meniji, Pero, Arena 22 | ako radna površina nekad stane, sama se vrati za oko 10 sekundi; otkucaj `ZASTOJ` i pošalji sliku |
| 5 | Ako se ekran zamrzne i **ne** vrati se za 30 sekundi | zapiši šta si radio, da li se miš pomerao i da li je bila crvena kutija |

## 4fy. Arena 22 iz kokpita (31. decembar 2026, runda 99)

Oko 12 minuta. Do sada probano samo u virtuelnoj mašini.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Programi › Igre i odličja › Arena 22, Enter | pogled iz kabine na trg uz Savu u zalasku; dole Neprijatelji, radar, TEMP, ŠTIT, BRZINA; slika |
| 2 | Pomeraj miš, drži levi taster | robot se okreće glatko, pokazivač se ne vidi, top puca; nišan pozeleni kad je droid blizu |
| 3 | Drži W i D zajedno, pa Q i E, pa strelice levo i desno | vozi i ide bočno istovremeno; strelice okreću |
| 4 | Esc, pa Enter; zatim taster Win usred runde | pauza, pokazivač se vraća; Enter nastavlja; taster Win isto pauzira i otvara meni |
| 5 | Pucaj bez prestanka | TEMP pocrveni, top stane, pa posle dve do tri sekunde opet radi |
| 6 | Pređi preko plavog, zelenog i crvenog jastučića | plavi te baci uvis, zeleni popravi štit, crveni boli |
| 7 | Gurni crveno-belu barijeru, obori lampu, skoči na Bumbara | barijera klizi, lampa se prevrne od tebe, droid je gotov |
| 8 | Runda 2: sačekaj raketu Stršljena | raketa te prati sa dimom; može da se obori hicem |
| 9 | K u igri tri puta, F dva puta | samo miš (guraj napred da voziš), samo tasteri, oba; fizika prosta i puna; ostaje i posle izlaska |
| 10 | Podešavanja › Uređaji, četiri reda *Arena 22* | isto što si izabrao u igri; *Brz* i *obrnut miš* rade u sledećoj igri |
| 11 | `ARENA22 BENCH` | slika u sekundi na tvom PC-ju; pošalji red |
| 12 | Odigraj ceo dan do kraja | tri runde, dve nadogradnje, priča, odličja; da li je preteško, prelako, ili kako treba? |

Isto kao lista: 1) pogled iz kabine; 2) miš i levi taster; 3) dva tastera zajedno; 4) Esc i Win; 5) pregrevanje; 6) jastučići; 7) fizika; 8) raketa; 9) K i F; 10) Podešavanja; 11) BENCH; 12) ceo dan.

## 4fx. Krupno slovo, jak kontrast, lupa (31. decembar 2026, runda 98)

Oko 8 minuta. Do sada probano samo u virtuelnoj mašini.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Win+A, *Krupno, kontrastno* | sto veći, belo na crnom, tekst u Neo DOS-u veći; isto još jednom vraća kako je bilo |
| 2 | Podešavanja › Korisnik i profili › *Jak kontrast* › Belo na crnom; zatim otvori Pero, NeoFilm, Hi Fi Sound Box, `TESTER PROZOR` | svaki je belo na crnom, izabrani red plav sa okvirom; slika svega što se teško čita |
| 3 | *Crno na belom*, dok je jedan od tih prozora otvoren | prozor se menja odmah |
| 4 | Pokazivač na crnom i na svetloj slici | crn sa jasnom belom ivicom; da li se lako nalazi? |
| 5 | *Pokazivač* › Crn, bela ivica, u tvom uobičajenom izgledu | isti pokazivač i tamo |
| 6 | Win i plus tri puta, pomeraj pokazivač | sočivo pored pokazivača, svaki put veće; Win i minus smanjuje, Win i Esc gasi |
| 7 | `LUPA 2 CEO`, pomeraj do ivica, zatim Alt+Tab | ceo ekran veći i gladak; izabrani prozor dolazi u vidik; da li je dovoljno brzo? |
| 8 | `LUPA SOCIVA OBRNI` | boje u sočivu obrnute; isto još jednom ih vraća; `LUPA OFF` |
| 9 | `ACCESS LARGE ON`, pa `ACCESS LARGE OFF` | sve krupno i belo na crnom; zatim nazad tvoj izgled i veličine |

## 4fw. Podešeno za ovaj PC (31. decembar 2026, runda 97)

Oko 10 minuta. **Ovo je merenje pre i posle.** Do sada probano samo u virtuelnoj mašini, čiji brojevi ne govore ništa o tvom računaru.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | **Pre updatea**, još na S-185: `BENCH`, slika | brojevi za poređenje |
| 2 | Posle updatea: `BENCH`, slika | nijedan broj ne sme biti više od desetine lošiji |
| 3 | `UGODI` | tvoj procesor, grafičke kartice, disk, broj L3 ostrva (3945WX treba da pokaže više od jednog); slika |
| 4 | `UGODI TEST DISK` | MB/s za svaku veličinu zahteva i najbolja; slika |
| 5 | Podešavanja › Ekran i napajanje › *Podešeno za ovaj PC*, pa Izmeri (T) | devet stubića posle nekoliko sekundi; slika |
| 6 | Koristi (U), pa malo radi: prozori, Soba, fotografije | brže ili isto; sve što je pogrešno nacrtano je greška, pošalji sliku |
| 7 | Vrati (V), opet pomeraj prozore; pa Koristi | vidiš li razliku golim okom? |
| 8 | Restart, `UGODI` | *U upotrebi: izmereno za ovaj računar* |
| 9 | Ubaci USB stik i sačekaj nekoliko sekundi | njegova ikona na stolu (u S-185 nije radilo); `HANGS` kaže da zastoja nije bilo |

## 4fv. Meniji, spiskovi, boje i F1 (31. decembar 2026, runda 96)

Oko 8 minuta. Do sada je probano samo u virtuelnoj mašini.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `LEKCIJE`, desni klik na lekciju; isto u `SOBA`, `IKONE UREDI`, `ZVUCNIFONT UREDI` i `TESTER PROZOR` | meni za ono na šta si kliknuo; siva stavka ne može sada; Esc zatvara samo meni |
| 2 | `BOJA`, povuci klizač, pa P i klik bilo gde na stolu | boja je sa tog mesta; Enter, pa Ctrl+V u Peru kuca njen kod; slika, molim |
| 3 | U `IKONE UREDI` pritisni C | isti birač; Enter vraća boju u set |
| 4 | `UI NOVI list`, `UI TEXT 0 Ime;God\|Ana;9\|Marko;41`, `UI SET 0 columns 2`, `UI SET 0 edit 1`, `UI PROZOR` | klik na naslov slaže, naslov se prevlači, drugi klik na red ga menja |
| 5 | Podešavanja › Izgled › *Dugmad u programima* › Iskra, pa `BOJA` | dugmad kao tasteri starog radija; da li ti se dopadaju? |
| 6 | F1 u prozorima Ikone, Lekcije, Boja i Soba | kratka pomoć preko prozora; bilo koji taster je sklanja |
| 7 | Sonic Catcher i Produkcija: desni klik › *Podešavanja zvuka* | otvara se Zvuk (do sada je greškom otvarao Mrežu) |

## 4fu. Pomoć uz tekst, bez modela (31. decembar 2026, runda 95)

Oko 7 minuta. Uzmi neki svoj duži tekst (.md, .txt, .html, .docx) sa bar jednim datumom koji tek dolazi. Do sada je probano samo u virtuelnoj mašini.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Otvori tekst u Peru, pa F8 (ili desni klik › *Pomoć uz ovaj tekst…*) | kartica uz desnu ivicu: sledeći korak, ključne rečenice, datumi, srodni tekstovi; slika, molim |
| 2 | Klik na ključnu rečenicu | Pero je označi u tekstu; rečenica je ista reč po reč |
| 3 | Pročitaj izabrane rečenice | da li kažu o čemu je tekst? Ako ne, pošalji tekst ili ga opiši |
| 4 | Klik na datum, pa `DANAS` u Neo DOS-u | [x] pored datuma, zadatak je u Danas sa fajlom |
| 5 | Klik na srodan tekst | otvara se u istom prozoru, a tvoj je sačuvan |
| 6 | Win+D, `ZABELEZI zovi banku u petak`, pa `POMOZI BELESKE DODAJ` | beleška je u Danas sa pravim datumom petka |
| 7 | `POMOZI` | jedna do tri stvari koje čekaju |

## 4ft. Lekcija kao kartica pored programa (31. decembar 2026, runda 94)

Oko 5 minuta. Do sada je probano samo u virtuelnoj mašini, na malom ekranu.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pomoć › Učenje › *Lekcije…* | devet lekcija, prva je Prvi koraci |
| 2 | Izaberi Pero (Enter), pa P | otvara se Pero, a uz desnu ivicu ekrana mala kartica sa prvim korakom; ne pokriva Pero; slika, molim |
| 3 | Klikni H1, napiši naslov, Ctrl+S, pa *Proveri* na kartici | *Odlično, urađeno*, prva crtica zelena |
| 4 | *Dalje*, pa odmah *Proveri* | *Još nije: ne vidim to u fajlu* |
| 5 | Zatvori Pero sa Esc, pa *Otvori* na kartici | Pero se opet otvara sa tvojim tekstom |
| 6 | Završi lekciju, pa opet Pomoć › Učenje › *Lekcije…* | kvačica pored Pera; ostaje i posle restarta |
| 7 | Bilo koji priručnik (F2), na kraj | red *Lekcija uz program: Pomoć › Učenje › Lekcije…* |

## 4fs. Popravke iz S-184: čuvar zamrzavanja, diskovi na stolu, meke kontrole (31. decembar 2026, update S-185)

Oko 10 minuta, sa jednim USB stikom. Do sada je probano samo u virtuelnoj mašini.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Otkucaj `ZASTOJ` odmah posle pokretanja | kaže da od starta nije bilo zastoja |
| 2 | Radi normalno; ako se Neo zamrzne, sačekaj do 30 sekundi | crvena kutija gore na ekranu sa razlogom; **slikaj je telefonom** (redovi *Waits at:* i *Taken at:* su najvažniji), pa Reset. Ako kutija ne dođe, javi i to |
| 3 | Pogledaj radni sto, pa utakni USB stik | ikone `DH1:` (Windows) i `DH2:` (DATA) sa imenima particija; ikona stika dođe za oko dve sekunde i ode kad ga izvučeš |
| 4 | Dupli klik na ikonu DATA, pa u Neo DOS-u `DIR DATA:` | otvara se fioka sa tvojim fajlovima; isti spisak u Neo DOS-u (disk se samo čita, ništa se ne upisuje) |
| 5 | Imena ispod ikona na svetloj i na tamnoj pozadini | čitaju se i pre nego što ih izabereš |
| 6 | Dugmad na Traci (Brzi panel, izgled, jezik), prekidači u Podešavanjima | zaobljena u mekim izgledima, četvrtasta u Classic, AROS i GEM izgledu; slika, molim |

## 4fr. Pero kao na papiru (31. decembar 2026, runda 93)

Oko 10 minuta, sa tvojim `.md` i `.html` fajlovima. Zasad provereno samo u virtuelnoj mašini.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `PERO OTVORI DH0:Documents/proba.md`, klikni *H1*, napiši naslov, Enter, nekoliko reči | beo list; naslov je velik, Enter vraća na običan tekst |
| 2 | Obeleži reč (Shift i strelice, ili Shift i klik), *B*, pa *I* | jaka je i nakošena; dugmad svetle kad je kursor na njoj |
| 3 | *·*, tri stavke sa Enter, pa Enter na praznoj | lista sa tačkama, a prazna stavka je završava |
| 4 | *Tabela*, piši, Tab kroz polja do kraja | polja rastu sa rečima; Tab u poslednjem pravi nov red |
| 5 | *Slika*, ime JPEG-a sa tvog diska | fotografija je umanjena, sa imenom ispod |
| 6 | Obeleži reči, Ctrl+K, adresa, Enter | plav podvučen link; adresa je u statusnom redu |
| 7 | F5, pogledaj, F5 | oznake iz fajla, pa opet strana, kursor na istom mestu |
| 8 | Delete, Backspace, nekoliko puta Ctrl+U | briše napred i nazad; poništavanje vraća |
| 9 | Otvori veb stranu sačuvanu sa interneta (`.html`), promeni reč, Ctrl+S | tekst, tabele i linkovi su tu; skripte i obrasci su sivi okviri; u fajlu je promenjena samo tvoja reč |
| 10 | `PERO ODSTAMPANO` i fajl, pa `PERO IZVEZI` … `HTML`, otvori na Windows-u | isti naslovi, liste i tabela |
| 11 | Podešavanja › Jezik i tastatura › *Pero prikazuje* › *Oznake*, pa otvori dokument; vrati | otvara se sa oznakama; F5 i dalje menja |
| 12 | F1, F2, desni klik, F6 i strelice | pomoć, priručnik, meni, i traka bez miša |

Isto kao lista: 1) naslov; 2) jako i kurziv; 3) lista; 4) tabela; 5) slika; 6) link; 7) F5; 8) Delete i poništavanje; 9) veb strana; 10) izvoz; 11) Podešavanja; 12) pomoć i tasteri.

## 4fq. Sonic Catcher: snimi zvuk (31. decembar 2026, runda 92)

Oko 10 minuta, sa mikrofonom (ili telefonom na kablu u plavom ulazu). Snimanje sa ugrađenog zvučnog čipa je probano u virtuelnoj mašini; **snimanje preko USB-a, kao na WRX80 ploči i sa veb kamere, nije nikad probano na pravom uređaju**, pa je ova lista važna.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `UHVATI SPISAK` | ulazi zvučne karte i USB mikrofona; slika, molim |
| 2 | `UHVATI PROBA 5` dok pričaš | stubić skače sa glasom, *izgubljeno 0* |
| 3 | Ako je tišina: `UHVATI SA 2`, `3`…, pa opet `UHVATI PROBA 5` | zapiši koji broj je koji ulaz |
| 4 | Neo meni › Programi › Hi Fi Sound Box › *Snimi zvuk*, pričaj | zeleni merači i talas se kreću; piše da se još ništa ne čuva |
| 5 | R, nekoliko rečenica, R, pa Razmak | snimak je u spisku i čuješ sebe pravom brzinom i visinom, bez pucketanja |
| 6 | + nekoliko puta, glasno i tiho | žuto pri vrhu, PREK kad je preglasno |
| 7 | W, R, sačekaj tri sekunde, pa progovori | snimak počinje od tvog glasa |
| 8 | K (24 kHz mono), jedan snimak, L | snimak i glasnija kopija pored njega |
| 9 | Snimi minut muzike sa linijskog ulaza | `snimak-…`, `_2`, `_3`: Hi Fi Sound Box ih pušta redom, bez rupe |
| 10 | Pusti pesmu u Hi Fi Sound Box-u, zatvori, snimi, pa opet pusti | puštanje i dalje radi posle snimanja |
| 11 | Kopiraj snimak na stik i pusti ga u Windows-u | zvuči isto |
| 12 | `PRIVACY ON`, `UHVATI`, pa `PRIVACY OFF` | snimanje je odbijeno dok je prekidač za privatnost uključen |
| 13 | F1, F2, desni klik, *Lekcije* › Sonic Catcher | pomoć, priručnik, meni i lekcija na srpskom |

Isto kao lista: 1) ulazi; 2) proba; 3) pravi ulaz; 4) prozor; 5) snimi i poslušaj; 6) jačina; 7) čekaj zvuk; 8) glas i glasnije; 9) dug snimak; 10) puštanje posle snimanja; 11) u Windows-u; 12) privatnost; 13) pomoć.

## 4fp. Produkcija: pravi svoju muziku (31. decembar 2026, runda 91)

Oko 15 minuta. Do sada je probano u virtuelnoj mašini; po sluhu i na pravom računaru još ne.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Neo meni › Programi › Hi Fi Sound Box › *Napravi muziku*, zatvori sa Esc, pa `PRODUKCIJA DEMO` | prvo prazna pesma, pa prozor sa gotovim čočekom u 9/8; slika, molim |
| 2 | Razmak | bubnjevi idu u krug bez rupa, narandžasti stub pokazuje korak |
| 3 | Dok svira, klikni prazan kvadratić u redu *Zvono*, pa opet | čuje se posle oko pola sekunde, pa nestane |
| 4 | Tab dvaput (melodija), klikni jednu notu, pa polje iznad | nota nestane, nova se čuje; siva polja su van lestvice |
| 5 | Taster 2, Razmak | cela pesma; linija prelazi preko taktova, akordi postaju jači |
| 6 | Taster 3, povuci klizače klikom, Q i W | jačina, mesto, odjek i ton se menjaju; prozor je mono pa se *Mesto* čuje samo u WAV-u |
| 7 | T, Shift+T, M, K, L, G, pa U nekoliko puta | tempo, takt, ton, lestvica i sving se menjaju; U vraća unazad |
| 8 | I na basu, pa na melodiji | sledeći zvuk se odmah čuje; napiši koji zvuči loše |
| 9 | E | *Gotovo: 6 fajlova*; `SOUNDBOX` pušta `cocek.wav`, stereo; zapiši koliko je trajao izvoz |
| 10 | Kopiraj `cocek.mid` na stik i otvori ga u Windows-u | isti čoček, u drugim zvucima |
| 11 | Neki MIDI fajl sa stika: O, Enter | piše koliko nota je uzeto; svira prepoznatljivo |
| 12 | Promeni nešto i zatvori sa Esc bez S, pa `PRODUKCIJA` | tu si gde si stao, sa izmenom i zvezdicom |
| 13 | F1, F2, desni klik, *Lekcije* › Produkcija | pomoć, priručnik, meni i lekcija na srpskom |

Isto kao lista: 1) otvori; 2) pusti; 3) menjaj dok svira; 4) melodija; 5) pesma; 6) mikser; 7) tempo i takt; 8) zvuci; 9) izvoz; 10) MIDI u Windows-u; 11) uvoz; 12) nastavi; 13) pomoć.

## 4fo. Radio u Hi Fi Sound Box-u (31. decembar 2026, runda 90)

Oko 10 minuta, sa uključenim LAN kablom (`NET` pokazuje adresu). Spisak dolazi sa radio-browser.info; Neo mu šalje samo zemlju ili reč koju tražiš. Do sada je probano samo sa probnom stanicom u virtuelnoj mašini, pa su prave stanice ovde prvi put.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Neo meni › Programi › Hi Fi Sound Box › *Radio · srpske stanice* (ili `RADIO`) | *Tražim srpske stanice…*, pa prozor sa imenima i *uživo* umesto dužine; slika spiska, molim |
| 2 | Enter na stanici | svira za nekoliko sekundi, stubići i VU se kreću, ime pesme piše dole (ako ga stanica šalje) |
| 3 | Pusti da svira 10 minuta | bez rupa i skokova; zapiši stanicu ako ih ima |
| 4 | Razmak, sačekaj, Razmak | tišina, pa opet stanica, uživo |
| 5 | Klik na ime na Traci | prozor ide na Traku, radio svira dalje; ime pesme klizi tamo |
| 6 | Probaj sve stanice sa spiska | svaka svira, ili rečenica dole kaže zašto ne (https, AAC, ne odgovara); zapiši koje ne sviraju |
| 7 | `RADIO LIST bih`, `RADIO GENRE narodna`, `RADIO FIND beograd` | svaki put nov spisak; `RADIO PLAY 1` pušta prvu |
| 8 | `RADIO ADD http://… Moja stanica` sa adresom koju znaš, pa `RADIO STATIONS` | tvoja stanica stoji prva i ostaje posle restarta |
| 9 | R u prozoru, desetak puta | svaki put opet spisak, ništa ne pada |
| 10 | Izvuci LAN kabl dok svira, pa ga vrati | *Stanica je stala* posle nekog vremena, sto radi; Enter je zove opet |

Isto kao lista: 1) otvori; 2) pusti; 3) 10 minuta; 4) pauza; 5) Traka; 6) sve stanice; 7) drugi spiskovi; 8) svoja; 9) R; 10) kabl.

## 4fn. Mini plejer na Traci (31. decembar 2026, runda 89)

Oko 5 minuta, sa nekoliko MP3 ili WAV fajlova u `DH0:Music/` (ili `SAMPLES MAKE`, pa `SOUNDBOX SAMPLES:`).

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Neo meni › Programi › Hi Fi Sound Box, Enter na pesmi | pored dugmeta Brzog panela: prethodna, pauza, sledeća, mali pokretni stubići i ime pesme; dugačko ime klizi |
| 2 | Klikni pauzu, nastavak, sledeću, prethodnu na Traci | muzika to uradi odmah |
| 3 | Klikni ime | prozor ide na Traku, muzika svira dalje; opet: prozor se vraća |
| 4 | Okreći točkić iznad mini plejera | muzika je glasnija i tiša (*Jačina muzike* u prozoru); ostali zvuci ostaju isti |
| 5 | Desni klik na njega | sledeća koža prozora |
| 6 | Podešavanja › Meniji › *Mini plejer na Traci* isključi, pa uključi (ili M u prozoru) | nestaje, vraća se obično dugme prozora; pa se opet pojavi |
| 7 | Esc u prozoru | mini plejer nestaje |

Isto kao lista: 1) vidi se; 2) dugmad; 3) ime; 4) točkić; 5) koža; 6) isključi i uključi; 7) zatvoreno.

## 4fm. Tiha zvučna podloga i stanje kao zvuk (31. decembar 2026, runda 88)

Oko 8 minuta, sa uključenim zvučnicima (line out). Sve je isključeno dok ga ne uključiš.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Neo meni › Podešavanja › Zvuk › *Ambijentalni zvuk › Kiša* | meka kiša koja polako ulazi, bez prekida i pucketanja; pusti je minut |
| 2 | *Glasnoća ambijenta* na 60 %, pa na 10 % | glasnije, pa jedva čujno |
| 3 | More, Kafe, Kafana noću, Radio, Prati izgled | svaki je drugačiji; zapiši koji ti ne zvuči dobro |
| 4 | Dok kiša traje, pusti muziku u Hi Fi Sound Box-u, pa je zaustavi | na USB zvuku kiša je ispod muzike; na zvučnom čipu čeka i vraća se posle |
| 5 | `FOCUS WORK`, `AMBIJENT`, `FOCUS OFF` | tišina u Fokusu, *sada ćuti: Fokus je uključen*; kiša se vraća |
| 6 | Brzi panel (Win+A) › *Ambijentalni zvuk*, dva puta | isključeno, pa opet poslednji |
| 7 | Uključi *Stanje kao zvuk*, `AMBIJENT STANJE PROBA`, pa `COPY` fascikle sa više od deset fajlova | osam tonova naviše i jedan dubok; kopiranje raste do kraja |
| 8 | Ponovo pokreni Neo | opet se čuje ono što je izabrano |
| 9 | *Ambijentalni zvuk › Isključen* | tišina |

Isto kao lista: 1) kiša; 2) glasnoća; 3) ostali; 4) ispod muzike; 5) Fokus; 6) Brzi panel; 7) kopiranje kao zvuk; 8) posle ponovnog pokretanja; 9) isključeno.

## 4fl. Tvoji zvuci: uređivač zvučnog fonta, zvuci prozora, klikovi i izgovoreni trenuci (31. decembar 2026, runda 87)

Oko 10 minuta, sa uključenim zvučnicima (line out).

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Neo meni › Podešavanja › Zvuk › *Zvučni font › Prati izgled*, pa otvori, umanji, vrati i zatvori prozor | kratak zvuk za svaku radnju, nikad glasniji od muzike |
| 2 | *Glasnoća trenutaka* na 40 %, pa otvori prozor | isti zvuk, tiši; muzika zadržava jačinu |
| 3 | *Uredi zvučni font* (ili `ZVUCNIFONT UREDI`), klikni *Gotovo*, klikni više u prvom stubiću, N, U | čuješ trenutak; ton raste; jedna nota više; nota opet nestaje |
| 4 | F1, pa F2, pa Esc | kratka pomoć, priručnik, nazad u uređivač |
| 5 | W kad na `DH0:` ili stiku ima WAV (`TALAS NEW 300`, `TALAS SAVE DH0:udar.wav` ga pravi) | spisak WAV fajlova; Enter ga stavlja u trenutak |
| 6 | S, pa Podešavanja › Zvuk | *Sačuvano i u upotrebi: SOUNDS:moj.neosound*; svetli *Moj*; *Prati izgled* vraća zvuke izgleda |
| 7 | E, pa `ZVUCNIFONT UVEZI DH0:moj.neosound.zip` | jedan ZIP sa fontom, i vraćen nazad |
| 8 | Pusti muziku u Hi Fi Sound Box-u, pa `SOUNDFONT MOMENT done` u Neo DOS-u | trenutak se čuje preko muzike, muzika ne staje |
| 9 | Uključi *Klikovi koje osećaš*; povuci klizač do kraja, prisloni prozor (Win+levo), drži dugme miša na stolu, okreni točkić | svaki put vrlo kratak mek klik |
| 10 | `ACCESS CAPTIONS ON`, `SOUNDFONT SAY ON`, `SOUNDFONT MOMENT save` | reči na stolu, i mali glas ih kaže |
| 11 | Arena 22 sa uključenim zvučnim fontom: završi rundu, izgubi igru | *gotovo* i *greška* tvog fonta među zvucima igre |
| 12 | `BASIC ZVUK TRENUTAK "done"` (EN `SOUND MOMENT "done"`) | trenutak se čuje |

Isto kao lista: 1) prozori se čuju; 2) jačina; 3) uređivač; 4) F1 i F2; 5) WAV; 6) čuvanje i Moj; 7) ZIP tamo i nazad; 8) preko muzike; 9) klikovi; 10) reči i glas; 11) Arena 22; 12) Neo BASIC.

## 4fk. Popravljen pad sa NVMe diskom: izveštaj o zdravlju diska (31. decembar 2026, update S-183)

Oko 10 minuta, na instaliranom Neo-u (NVMe disk), posle osvežavanja na S-183. Do sada je Neo tražio od NVMe diska izveštaj o zdravlju u memoriju koju je već vratio sistemu, pa je disk pisao preko memorije drugog programa: Neo je mogao da stane sa Guru Meditation ubrzo posle starta, ili da prozor skoči.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pokreni Neo sa NVMe diska i ostavi ga na radnom stolu 10 minuta | **nema Guru Meditation**, nijedan prozor ne skače sam; slika ako se desi (zapiši broj) |
| 2 | `DISKHEALTH` (ili `ZDRAVLJEDISKA`) | model tvog diska, temperatura, potrošen vek i ocena; pitaj tri puta zaredom, i dalje bez pada |
| 3 | Pogledaj tanku traku stanja ispod trake menija | nema žutog reda o disku ako je disk zdrav; klik kaže zašto |
| 4 | Nekoliko puta otvori i zatvori Pero, Hi Fi Sound Box i Fioku | sve se otvara i zatvara kao ranije |

Isto kao lista: 1) 10 minuta na stolu, bez pada; 2) DISKHEALTH tri puta; 3) traka stanja; 4) programi se otvaraju i zatvaraju.

## 4fi. Pero otvara i čuva Word i LibreOffice dokumente (30. decembar 2026, korak 766, Perova polovina)

Oko 10 minuta. Ponesi na stiku (ili stavi u `DH0:Documents/`) jedan pravi `.docx` iz Word-a i jedan `.odt` iz LibreOffice-a, najbolje sa naslovima, jakim slovima, listom, tabelom i slikom.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `PERO OTVORI USB0:tvoj.docx` (ili dupli klik na njega u Fioci, ili `OTVORI USB0:tvoj.docx`) | Perov prozor, donji red kaže *Markdown · DOCX*; naslovi sa `#`, **jako** i liste kao u Word-u; slika prozora, molim |
| 2 | Ako dokument ima slike ili fusnote | Neo DOS kaže *N stvari (slike, fusnote, komentari, okviri) Pero ne čuva u tekstu; original je sačuvan kao* `tvoj.orig.docx` |
| 3 | Promeni reč, Ctrl+S, Esc | sačuvano; na Windows-u Word otvara `tvoj.docx` sa tvojom izmenom, naslovi su i dalje naslovi, lista i dalje lista (slike su u `tvoj.orig.docx`) |
| 4 | Isto sa tvojim `.odt` | donji red kaže *Markdown · ODT*; LibreOffice ga otvara posle čuvanja |
| 5 | `PRETVORI DH0:Documents/Beleska.md` | spisak sada nudi i *DOCX Word dokument* i *ODT LibreOffice dokument* |
| 6 | `PRETVORI DH0:Documents/Beleska.md U DOCX` i `… U ODT` | *Pretvoreno: DH0:Documents/Beleska.docx* i `.odt`; oba se otvaraju u Word-u i LibreOffice-u na Windows-u, sa srpskim slovima (č, ć, ž, š, đ i ćirilica) |
| 7 | `PRETVORI USB0:tvoj.docx U MD`, pa `TYPE USB0:tvoj.md` | tekst kao Markdown |
| 8 | `PERO IZVEZI DH0:Documents/Beleska.md DOCX TO USB0:test.docx` | *Pero, izvoz: … → USB0:test.docx (docx)*; otvori ga na Windows-u |
| 9 | U Perovom prozoru F3 (*Otvori*) | i `.docx` i `.odt` fajlovi su u okviru |
| 10 | `PERO NEW DH0:Documents/nov.odt`, pa `PERO OTVORI DH0:Documents/nov.odt` | mali primer dokumenta otvara se u prozoru |

Isto kao lista: 1) Word dokument u Peru; 2) slike prebrojane, original sačuvan; 3) sačuvano, Word ga otvara; 4) isto sa ODT; 5) PRETVORI nudi DOCX i ODT; 6) beleška u DOCX i ODT; 7) DOCX u MD; 8) PERO IZVEZI DOCX; 9) F3 pokazuje docx i odt; 10) PERO NEW .odt.

## 4fj. 60 ikona, svoje ikone izgleda, mešanje setova (30. decembar 2026, runda 86)

Oko 4 minuta, tastatura i miš.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `ICONS LIST` | 60 ikona u četiri grupe (diskovi i uređaji, fioke, vrste fajlova, sistem i programi), svaka sa brojem |
| 2 | `DRAWER DH0: GO` | Markdown, HTML i Pero fajlovi imaju svoje ikone |
| 3 | Win+L na Korenje, pa na Spectrum, pa na Dečji meki | DH0: na stolu je kaseta u Spectrum-u; u Fioci je Muzika ploča u Korenju; Pomoć je nasmejano lice u Dečjem mekom |
| 4 | Izgled › Izgled › *Ikone › Veće na stolu* tri puta | DH0:, RAM: i Kanta na 64, pa 96, pa 16 px; kolona se širi i ništa se ne preklapa |
| 5 | `ICONS MIX drives neon`, pa `ICONS MIX` | diskovi na stolu u Noćnom neonu, ostalo u setu izgleda; spisak to kaže |
| 6 | `ICONS TAKE 6 geos` | Kanta na stolu u crno-belim GEOS pikselima |
| 7 | `ICONS EDIT 1`, nekoliko puta T, pa O, Esc | red *Na stolu i u Fioci iz seta: …* se menja sa svakim T; O je vraća |
| 8 | `THEME RESET` | *Icons back to factory*: ikone prate izgled, 48 px, bez mešanja |

Isto kao spisak: 1) ICONS LIST; 2) nove ikone fajlova u Fioci; 3) svoje ikone izgleda; 4) veće ikone na stolu; 5) ICONS MIX; 6) ICONS TAKE; 7) T i O u uređivaču; 8) THEME RESET.

## 4fh. Zvučni fontovi i klikovi koje osećaš (30. decembar 2026, runda 85)

Oko 4 minuta, sa uključenim zvučnicima (line out).

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `SOUNDFONT` (ili `ZVUCNIFONT`) | 33 fonta, po jedan za svaki izgled, i *Now: no font*; zvuci su tihi dok ne izabereš jedan |
| 2 | `SOUNDFONT USE AUTO`, pa nekoliko puta Win+L i posle svakog `SOUNDFONT PLAY done` | isti trenutak glasom svakog izgleda (zvonce, bipovi QL-a, marimba, frula, čip melodije…) |
| 3 | `SOUNDFONT MOMENTS` | 40 trenutaka u sedam grupa, svaki sa redom kad se čuje |
| 4 | `SOUNDFONT PLAY error frula`, `SOUNDFONT PLAY mail neon` | greška na fruli, pošta na sintisajzeru Noćnog neona |
| 5 | `SOUNDFONT MAKE moj FROM candy`, `SOUNDFONT INFO moj`, `SOUNDFONT USE moj` | *Made: SOUNDS:moj.neosound/font.txt*, *moments 40/40*, *your font moj*; promeni red u `DH0:sounds/moj.neosound/font.txt` u Peru i čuj ga |
| 6 | `ASSIGN` | `SOUNDS:` je DH0:sounds/ |
| 7 | `KLIKOVI ON`, pa `DRAWER DH0: GO` i strelica gore na prvoj ikoni | vrlo kratak tih klik na ivici (i u TESTER WINDOW i LEKCIJE) |
| 8 | `ZVUKPROFIL SASTANAK` | nijedan trenutak se ne čuje |

Isto kao spisak: 1) SOUNDFONT; 2) fontovi prate izgled; 3) MOMENTS; 4) PLAY u drugom fontu; 5) tvoj font; 6) SOUNDS:; 7) KLIKOVI; 8) tišina na sastanku.

## 4fg. Uređivač boja ikona (30. decembar 2026, runda 84)

Oko 3 minuta mišem.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Podešavanja › Izgled › *Ikone › Uredi boje…* (ili `ICONS EDIT`) | prozor *Ikone*: ikona velika levo, 16 boja seta gore desno, kutija novih boja ispod njih (slika) |
| 2 | Strelice levo i desno, ili klik na malu ikonu ispod velike | ikona se menja |
| 3 | Klik na plavu boju (četvrtu), pa na crvenu u kutiji | USB stik i svaki plavi deo odmah postaju crveni; red kaže *nije sačuvano* |
| 4 | S, pa Esc | *Saved iconset=mine*; ikone stola koriste tvoje boje |
| 5 | Opet `ICONS EDIT`, F, S | vraćaju se fabričke boje seta od kog si krenuo |
| 6 | `ICONS SET LOOK`, pa `ICONS SET MINE` | set izgleda, pa opet tvoj set |

Isto kao spisak: 1) uređivač; 2) izbor ikone; 3) promena boje; 4) S čuva; 5) F fabričke; 6) ICONS SET MINE.

## 4ff. Set ikona za svaki izgled (30. decembar 2026, runda 83)

Oko 3 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `ICONS SETS` | 33 seta, po jedan za svaki izgled, sa stilom (prelaz, ravno, pikseli, neon) i *<- sada* pored onog koji se koristi |
| 2 | Win+L nekoliko puta (ili Podešavanja › Izgled › drugi izgled) | ikone stola (DH0:, RAM:, Kanta) menjaju boju sa izgledom; GEOS crno-belo, Spectrum u ZX bojama, Noćni neon taman sa tirkiznim ivicama (fotografija) |
| 3 | `ICONS SET neon`, pa `DRAWER DH0: GO` | ikone Fioke u Noćnom neonu, bez obzira na izgled |
| 4 | `ICONS SET LOOK` | ikone opet prate izgled |
| 5 | Podešavanja › Izgled: *Ikone › Prate izgled* i *Ikone › Svi setovi* | isto kao 4 i 1 |
| 6 | `ICONS` | *33 look sets, each draws all 34 icons: 2244* i *ICONS: all good.* |

Isto kao spisak: 1) ICONS SETS; 2) ikone prate izgled; 3) ICONS SET neon; 4) ICONS SET LOOK; 5) Podešavanja › Izgled › Ikone; 6) provera ICONS.

## 4fe. Osnovni set ikona (30. decembar 2026, runda 82)

Oko 2 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pogledaj levu kolonu stola | DH0: kao siv disk sa zelenim svetlom, RAM: kao zelena memorijska pločica sa zlatnim nožicama, Kanta kao siva kofa (slika) |
| 2 | `ICONS` u Neo DOS-u | 34 ikone (od Diska do Slike diska), svaka u četiri veličine, pa *ICONS: all good.* (fotografija) |
| 3 | `DRAWER DH0: GO` | programi kao raketa, PDF sa crvenom trakom, slika kao brda i sunce, zvuk kao dve note, ZIP kao kutija sa rajsferšlusom, nepoznat fajl sa upitnikom |
| 4 | Traka menija › Prikaz › Izgled › Visok kontrast, pa opet pogledaj sto | tri ikone stola samo u crnoj, beloj i žutoj |
| 5 | Pomoć › Neo Kit › kartica *Ikone* | onoliko ikona koliko staje u karticu, sve oštre |

Isto kao spisak: 1) ikone stola; 2) ICONS; 3) ikone u Fioci po vrsti fajla; 4) visok kontrast; 5) kartica Ikone u Neo Kit-u.

## 4fd. Lekcije u prozoru (30. decembar 2026, runda 81)

Oko 3 minuta sa mišem.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Traka menija › Pomoć › Učenje › *Lekcije…* (ili `LEKCIJE`, EN `LESSONS`) | prozor *Lekcije* sa četiri lekcije: Pero, NeoFilm, Gramofon, Soba (slika) |
| 2 | Strelica dole, Enter (ili dva klika na lekciju) | koraci lekcije, iste reči kao `UCI FILM` |
| 3 | P | prozor se zatvara i otvara se NeoFilm, da probaš korake |
| 4 | Opet `LEKCIJE`, otvori lekciju, Esc, Esc | prvi Esc vraća na listu, drugi zatvara prozor |

Isto kao lista: 1) Pomoć › Lekcije; 2) koraci lekcije; 3) P za probu; 4) Esc nazad i zatvaranje.

## 4fc. Zdravlje diska na traci stanja (30. decembar 2026, runda 80)

Oko 1 minut.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `DISKHEALTH` | brojevi NVMe diska i presuda (slika) |
| 2 | `LIGHTS` (`SVETLA`) | sa zdravim diskom nema reda o disku; ako je presuda bila *pazi na njega* ili *disk se kvari*, žuti red o disku |
| 3 | Pogledaj tanku traku ispod trake menija | žuta samo kad te disk (ili nešto drugo) čeka |

Isto kao lista: 1) DISKHEALTH; 2) SVETLA; 3) traka.

## 4fb. Preimenovanje u Fioci tasterom F2 (30. decembar 2026, runda 79)

Oko 2 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `WRITE DH0:pismo.txt zdravo`, pa `DRAWER DH0: GO` | Fioka sa *pismo.txt* među ikonama |
| 2 | Klikni jednom na *pismo.txt*, pritisni F2 | red stanja kaže *Novo ime: pismo.txt* i ime je uokvireno (slika) |
| 3 | Četiri puta Backspace, ukucaj `md`, Enter | Neo DOS pokazuje *Renamed DH0:pismo.txt to DH0:pismomd*; ikona ima novo ime |
| 4 | Opet F2, pa Esc | staro ime ostaje |
| 5 | Desni klik na ikonu › *Preimenuj (F2)* | isto kao 2 |
| 6 | `UNDO` u Neo DOS-u | staro ime se vraća |

Isto kao lista: 1) Fioka; 2) F2; 3) Enter preimenuje; 4) Esc ostavlja; 5) stavka menija; 6) UNDO.

## 4fa. Upis slike na USB stik (30. decembar 2026, runda 78)

Oko 5 minuta. **Koristi rezervni stik: sve na njemu se briše.** Dva stika: jedan sa slikom (FAT32, sa Windows-a), drugi na koji se piše.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Na Windows-u kopiraj `neo-update.tar` (ili bilo koji mali .img) i njegov `.sha256` na prvi stik; u Neu `MOUNT` | oba stika na spisku kao USB0 i USB1 |
| 2 | `IMAGE WRITE USB0:<fajl> TO USB1` | *SHA-256 slike se slaže sa fajlom .sha256*, veličina slike, ime stika i upozorenje; još ništa nije upisano (slika) |
| 3 | Isto sa `DA` na kraju (EN `YES`) | procenti, pa *Upisano ... svaki deo pročitan nazad i isti* |
| 4 | `IMAGE WRITE USB0:<fajl> TO USB0 DA` | odbijeno: slika je na istom stiku koji bi se obrisao |
| 5 | Traka menija › Diskovi › *Upiši sliku na USB stik…* | Neo DOS pokazuje kako se koristi `IMAGE WRITE` |

Isto kao lista: 1) dva stika; 2) plan i upozorenje; 3) DA upisuje i proverava; 4) odbijeno sa istog stika; 5) stavka u meniju Diskovi.

## 4ez. Test vremena memorije za rad u realnom vremenu (30. decembar 2026, runda 77)

Oko 1 minut; ništa se ne klikće, pokretanje sve uradi.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pokreni sa `neo.test` (u meniju za start pritisni E i dodaj ga u red za pokretanje) | *Self-test: TLSF real-time allocator ok (... 3 steps per allocation and 3 per free at most (constant time) ...)*; slika |
| 2 | Uporedi broj *worst allocation ... cycles* sa onim iz QEMU-a (oko 670 000) | na Threadripper-u je mnogo manji; koraci ostaju 3 i 3 |

Isto kao lista: 1) red za TLSF kaže constant time; 2) broj ciklusa na pravom računaru.

## 4ey. Šta je novo u ovom izdanju i oznaka Generalka (30. decembar 2026, runda 76)

Oko 1 minut.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pomoć › O… › *Šta je novo u ovom izdanju* (ili `NOVO` / `WHATSNEW`) | spisak novina ovog izdanja na srpskom, prvi red kaže da je svako četvrto izdanje Generalka (slika) |
| 2 | `VER` | red *Izdanje: nove funkcije (svako četvrto je Generalka, samo popravke)* |
| 3 | Posle nadogradnje sa stika (`RENEWAL`) | *Šta je novo* pokazuje iste redove kao `NOVO`, prvi je vrsta izdanja |

Isto kao lista: 1) Šta je novo; 2) VER; 3) Obnova pokazuje iste novine.

## 4ex. Podešavanja ovog programa iz Hi Fi Sound Box-a, Pera, NeoFilm-a i Fioke (30. decembar 2026, runda 75)

Oko 3 minuta sa mišem.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `SOUNDBOX`, desni klik u prozoru › *Podešavanja ovog programa* | odmah se otvori prozor Podešavanja › Zvuk, dok Hi Fi Sound Box i dalje radi (slika) |
| 2 | Isto u Peru (`QUILL OPEN DH0:pismo.txt`) | Podešavanja › Jezik i tastatura |
| 3 | Isto u NeoFilm-u (`FILM`) | Podešavanja › Ekran i napajanje |
| 4 | Isto u Fioci (`DRAWER DH0: GO`) | Podešavanja › Izgled |
| 5 | Win+, (zarez) ili desni klik na naslov prozora › *Podešavanja ovog programa*, sa Hi Fi Sound Boxom napred | isto kao 1 (ranije je Neo DOS čekao da se Hi Fi Sound Box zatvori) |

Isto kao lista: 1) Hi Fi Sound Box › Zvuk; 2) Pero › Jezik; 3) NeoFilm › Ekran; 4) Fioka › Izgled; 5) Win+, i naslov prozora.

## 4ew. Skripte događaja u Podešavanjima i događaj čuvara ekrana (30. decembar 2026, runda 74)

Oko 3 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `PREFS WINDOW screen` (ili Podešavanja › Ekran i napajanje) | redovi *Skripte događaja* (prekidač), *Skripte događaja: spisak* i *Skripta kad krene čuvar* (slika) |
| 2 | *Skripta kad krene čuvar* › Otvori (ili `EVENTS EDIT blank`) | Pero otvara DH0:s/on-blank sa kratkim primerom u komentarima |
| 3 | Dopiši red `ECHO čuvar je krenuo`, Esc, pa `SAVER STARS` i `SAVER TEST` | čuvar ekrana krene, a u Neo DOS-u piše *Događaj blank* i *čuvar je krenuo* |
| 4 | Prekidač *Skripte događaja* na Isključeno, pa opet `SAVER TEST` | čuvar krene, skripta se ne pokreće |
| 5 | `EVENTS` | pet redova: start, network, stick, shutdown, blank |

Isto kao lista: 1) strana u Podešavanjima; 2) EVENTS EDIT; 3) događaj čuvara; 4) prekidač gasi; 5) EVENTS.
## 4ev. Zvuk na zvučnike, meni za start bez Windows-a, Neo DOS čeka u meniju, Hi Fi Sound Box (ranije Gramofon) sa MP3 i Hi-Fi (30. decembar 2026)

Oko 10 minuta, zvučnici na line out, jedan ili dva MP3 na stiku ili u `DH0:Music/`.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pokreni Neo sa diska (ili stika) i sačekaj 10 minuta, sa muzikom ili bez | **nema zamrzavanja**: HDMI zvuk je za sada isključen; `BOOTLOG sound` kaže *HDMI sound: off for now, sound goes to line out* i *controller ...:e2f7 is the graphics card's HDMI sound, off for now* |
| 2 | `SOUND TEST` | zvonce iz **zvučnika** (line out), ne iz monitora |
| 3 | `ZVUK IZLAZ HDMI` | *HDMI zvuk je za sada isključen, dok grafički drajver ne bude gotov; zvuk ide na zvučnike (line out).* |
| 4 | Restartuj i pogledaj Neo meni za start | redovi: Neo, samo tekst, samoprovera, restart kroz BIOS, Minimum, **UEFI podešavanja firmvera (BIOS)**; **nema reda za Windows**, pa ni pitanja za BitLocker. Windows: F11 pri startu, ili *UEFI podešavanja firmvera* |
| 5 | Radni sto posle starta | **nema Neo DOS prozora**; Neo meni › *Neo DOS* ga otvara (i onda ostaje kao ranije) |
| 6 | Dok je Neo DOS sklonjen: Neo meni › Pomoć › *Poslednji pad (GURU)* ili traka menija › Neo › *Provera sistema* | Neo DOS ostaje sklonjen; odgovor dolazi u prozoru **Neo kaže** (U redu, Kopiraj, gore/dole); kratak odgovor dolazi kao obaveštenje; slika |
| 7 | Otvori Neo DOS (Neo meni › Neo DOS), pa ista stavka menija | sada se naredba vidi u Neo DOS-u, kao ranije |
| 8 | Pomoć › Testiranje › *Testerski sto* | otvara se **prozor** sa zadacima (ne tekst u Neo DOS-u) |
| 9 | Neo meni › Programi › Hi Fi Sound Box | **Hi-Fi linija**: crno-srebrni uređaj sa ćilibarnim displejom, trakama nivoa i spektrom; u izgledu Korenje ostaje gramofon; slika |
| 10 | U Hi Fi Sound Box-u pritisni **O** (ili dugme *O fascikla…*) | birač fascikli: *Pusti ovu*, `..`, diskovi, fascikle sa brojem pesama; Enter otvara fasciklu, prvi red je pušta |
| 11 | Izaberi fasciklu sa MP3 fajlovima, Enter na pesmu | MP3 svira; displej kaže *SVIRA MP3*, vreme ide, spektar se miče uz muziku; javi ako secka (dekoder radi samo na procesoru) |
| 12 | Pritisni **V** dva puta, pa još jednom | spektar, talas (osciloskop), nazad na displej; pamti se i posle zatvaranja |
| 13 | Strelice desno i levo na MP3 pesmi | 5 sekundi napred i nazad |
| 14 | Neo meni › Hi Fi Sound Box na stolu (pločica), van Korenja | Hi-Fi pločica sa displejom; u Korenju ploča i vizualizacija **ispod** gramofona, ne preko njega; slika |

Isto kao lista: 1) nema zamrzavanja, HDMI isključen; 2) SOUND TEST na zvučnicima; 3) ZVUK IZLAZ HDMI je isključen; 4) nema Windows-a u meniju za start; 5) nema Neo DOS-a pri startu; 6) prozor Neo kaže; 7) otvoren Neo DOS, pa meni; 8) prozor Testerskog stola; 9) Gramofon Hi-Fi; 10) birač fascikli; 11) MP3 svira; 12) V za spektar i talas; 13) strelice na MP3; 14) pločica.

## 4eu. Zaključan ekran sa skrivenim porukama, cela poruka u ostavu (26. decembar 2026, runda 73)

Oko 2 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `TIMER 0:05`, pa odmah `LOCK` (ili Win+Shift+L) | ekran *Zaključano* preko svega; prozori ostaju otvoreni (ranije je zaključavanje zatvaralo prednji prozor i ekran se nije video) |
| 2 | Sačekaj 5 sekundi | na zaključanom ekranu piše *Poruka čeka: 1 (skrivene)*, bez teksta poruke (slika) |
| 3 | Enter (ili PIN pa Enter) | radni sto se vrati, Dijana tek tada kaže *Vreme je isteklo!* |
| 4 | `VER`, pa desni klik u Neo DOS prozoru › *Kopiraj celu poruku* | Neo DOS kaže da je ceo izlaz poslednje naredbe u ostavi |
| 5 | Desni klik › *Ostava u ćirilicu*, pa *Ostava u latinicu* | Neo DOS pokaže ostavu ćirilicom, pa latinicom |

Isto kao lista: 1) LOCK pokazuje ekran; 2) broj skrivenih poruka; 3) poruka posle otključavanja; 4) Kopiraj celu poruku; 5) ćirilica i latinica.

## 4et. Fioka sa tasterima i mišem, i tri popravke (26. decembar 2026, runda 72)

Oko 4 minuta sa mišem i zvučnikom.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Diskovi › *Fioka DH0: sa ikonama* (ili `DRAWER DH0: GO`) | prozor *Fioka*, prva ikona plava; Neo DOS kaže koji tasteri rade |
| 2 | Strelice, pa strelica dole na poslednjem redu | plavi okvir ide po ikonama; dole se fioka pomeri za red ako ima još fajlova (slika) |
| 3 | `H`, pa `H` (ili F3); `N` (ili F4) | skriveni fajlovi se pojave i nestanu; beleške nestanu i vrate se |
| 4 | Desni klik u Fioci | meni *Otvori, Skriveni fajlovi, Beleške, Kopiraj vezu, Nazad u Neo DOS*, taster pored svake stavke |
| 5 | Klik na ikonu, pa još jedan klik na istu (ili Enter) | prvi klik je bira, drugi je otvara kao `OPEN` (zvuk u Talasu, tekst u Peru) |
| 6 | `L`, pa Esc, pa `CLIP` | `neo:folder/DH0:`; posle Esc Fioka ostaje otvorena, Neo DOS je slobodan |
| 7 | `SET lang sr`, pa `SOBA` | naslov prozora i dugme na Traci kažu *Soba* (ranije *Room*) |
| 8 | `GRAMOPHONE DH0:Music/` na računaru sa HDA zvučnom kartom (ugrađeni zvuk), Enter | pesma svira, vreme ide (ranije je stajalo na 0:00 / 0:00); na kraju diska odmah piše *Kraj diska.* |
| 9 | `VIDEO TITLE VHS Leto na Adi`, `FILM`, Tab, izaberi vhs-leto-na-adi.ass, Enter | na nivou Brzo se pojavi traka T sa naslovom (ranije se naslov nije video ni na jednoj traci) |

Isto kao lista: 1) Fioka sa tasterima; 2) strelice i pomeranje; 3) H i N; 4) desni klik; 5) dva klika otvaraju; 6) L i Esc; 7) Soba; 8) Gramofon sa HDA; 9) traka T u NeoFilm-u.

## 4es. Beleške, skriveni fajlovi i veza u Fioci (26. decembar 2026, runda 71)

Oko 2 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `ECHO zdravo > DH0:pismo.txt`, `ECHO tajna > DH0:.skriven`, `FILENOTE DH0:pismo.txt "Za baku"`, pa `DRAWER DH0:` (ili Diskovi › *Fioka DH0: sa ikonama*) | pismo.txt ima žuti ugao i *Za baku* ispod imena; .skriven se ne vidi; traka dole i Neo DOS kažu koliko je fajlova skriveno (slika) |
| 2 | `DRAWER HIDDEN ON`, pa `DRAWER HIDDEN OFF` | skriveni fajlovi se pojave (sa sivom crtom ispod), pa opet nestanu |
| 3 | `DRAWER NOTES OFF`, pa `DRAWER NOTES ON` | beleške nestanu i vrate se |
| 4 | `DRAWER LINK` (ili Diskovi › *Fioka › Kopiraj vezu*), pa `CLIP` | `neo:folder/DH0:`; ukucana veza nabraja DH0: |

Isto kao lista: 1) beleška i broj skrivenih; 2) HIDDEN; 3) NOTES; 4) LINK.

## 4er. Pauza iz Domara i Neo DOS-a (26. decembar 2026, runda 70)

Oko 1 minut.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `RUN hello-window &` (& ostavlja Neo DOS slobodnim), pa `FREEZE hello-window` | prozor se zaledi sa pahuljom, kao sa dugmetom na Traci (slika) |
| 2 | `THAW hello-window` | inje nestaje, prozor je opet živ |
| 3 | `CARETAKER` (`DOMAR`), pa *Stani* u redu hello-window, pa *Kreni* | prozor se zaledi i odledi sa dugmetom |

Isto kao lista: 1) FREEZE zaleđuje; 2) THAW odleđuje; 3) Domarovo Stani i Kreni.

## 4eq. Pauza programa i veza do Podešavanja (26. decembar 2026, runda 69)

Oko 2 minuta sa mišem.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `RUN hello-window`, pa desni klik na njegovo dugme *Zdravo!* na Traci › *Pauza ili nastavak* | prozor pobledi kao zaleđeno staklo sa plavom pahuljom u sredini; mala pahuljica na dugmetu na Traci (slika) |
| 2 | Ista stavka ponovo | inje nestaje, prozor je opet živ |
| 3 | Ista stavka na Peru (`QUILL OPEN RAM:a.txt`) | ništa se ne pauzira; Dijana kaže da prozor radi u Neo DOS-u, koji se ne pauzira |
| 4 | Podešavanja › Izgled › *Kopiraj vezu* (gore desno), pa `CLIP` u Neo DOS-u | dugme kaže *Veza kopirana*; CLIP pokazuje `neo:prefs/look`; ukucana veza otvara stranu Izgled |

Isto kao lista: 1) pauza, inje; 2) nastavak; 3) Pero se ne pauzira; 4) Kopiraj vezu.

## 4ep. Zaobljeni meniji (26. decembar 2026, runda 68)

Oko 1 minut sa mišem.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | U zaobljenom izgledu (Neo Srebro, Ratluk) otvori *Prikaz* na traci menija, pa *Izgled ›* | meni i podmeni imaju male zaobljene uglove, kao prozori (slika) |
| 2 | Desni klik na pločicu, pa otvori Neo meni | isti zaobljeni uglovi |
| 3 | Win+L do ICE izgleda | meniji su opet četvrtasti |
| 4 | `MENU SET ROUND OFF` (ili Podešavanja › Izgled › *Zaobljeni meniji*), pa `MENU SET ROUND ON` | četvrtasti meniji u svakom izgledu, pa opet zaobljeni |

Isto kao lista: 1) Prikaz i Izgled › zaobljeni; 2) desni klik i Neo meni; 3) ICE četvrtast; 4) OFF i ON.

## 4eo. Providna Traka (26. decembar 2026, runda 67)

Oko 1 minut.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `MENU SET TRANSLUCENT 60` (ili Podešavanja › Izgled › *Providna Traka i meni*) | Traka dole i traka menija gore blago uzimaju boje stola iza sebe (slika) |
| 2 | Promeni izgled sa Win+L nekoliko puta | trake prate svaki novi sto |
| 3 | `MENU SET TRANSLUCENT 0` | trake su opet pune |

Isto kao lista: 1) providnost uključena; 2) prati izgled; 3) isključeno.

## 4en. Diskovi i Kanta na stolu (26. decembar 2026, runda 66)

Oko 2 minuta sa mišem.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pogledaj vrh leve kolone stola | tri ikone: DH0:, RAM: i Kanta (slika) |
| 2 | Dupli klik na *DH0:* | Neo DOS dolazi napred i pokazuje DH0: kao fioku sa ikonama (`drawer DH0:`) |
| 3 | Dupli klik na Kantu | Neo DOS pokazuje šta je u Kanti (`bin`) |
| 4 | `STO IKONE NE`, pa `STO IKONE DA`; i Podešavanja › Izgled › *Diskovi i Kanta na stolu* | ikone odlaze i vraćaju se; prozor spušten u ikonu (`ICONIFY`) stoji ispod njih |

Isto kao lista: 1) tri ikone; 2) DH0: se otvara; 3) Kanta se otvara; 4) NE i DA.

## 4em. Izgled Meko za decu (26. decembar 2026, runda 65)

Oko 2 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Prikaz › Izgled › *Izgled › Meko za decu* (ili `SETENV SAVE look meko`, EN `kidsoft`) | sto od nebeskoplave do livadske zelene sa velikim mekim mehurićima, sunčano žute trake naslova, debele zaobljene ivice prozora (slika) |
| 2 | `TESTER WINDOW`, pa redom tri okrugla dugmeta | krupna okrugla dugmad sa belim znacima: plavi minus spušta, zeleni kvadrat uvećava, crveni krstić zatvara |
| 3 | Win+L posle Noćnog neona; `LOOKMENU` | Meko za decu je poslednji izgled; Dijana kaže *Meko za decu: krupno, šareno, bez sitnica.* |

Isto kao lista: 1) Meko za decu uključeno; 2) krupna dugmad rade; 3) Win+L i LOOKMENU.

## 4el. Izgled Noćni neon (26. decembar 2026, runda 64)

Oko 2 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Prikaz › Izgled › *Izgled › Noćni neon* (ili `SETENV SAVE look nocnineon`, EN `neon`) | tamnoljubičast sto sa nizom kuća na dnu, krovovi i natpisi obrubljeni ružičastim, cijan, ljubičastim i narandžastim neonom (slika) |
| 2 | `PERO OTVORI RAM:a.md`, `TESTER WINDOW` | svaki prozor ima svoj neonski obrub i boju imena (isti prozor uvek istu boju); tri neonska prstena: cijan spušta, narandžasti uvećava, ružičasti zatvara |
| 3 | Win+L posle Ratluka; `LOOKMENU` | Noćni neon je poslednji izgled; Dijana kaže *Noćni neon: Terazije posle ponoći.* |

Isto kao lista: 1) Noćni neon uključen; 2) neonski obrubi i prstenovi rade; 3) Win+L i LOOKMENU.

## 4ek. Izgled Ratluk (26. decembar 2026, runda 63)

Oko 2 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Prikaz › Izgled › *Izgled › Ratluk* (ili `SETENV SAVE look ratluk`, EN `candy`) | sto od ružičaste do pistać boje sa mekim prugama, ružičaste sjajne trake naslova sa odsjajem gore, okrugla dugmad u naslovu: pistać spušta, med uvećava, ružičasto zatvara (slika) |
| 2 | `PERO OTVORI RAM:a.md`, pa redom tri okrugla dugmeta | svako radi isto što i kvadrat u drugim izgledima |
| 3 | Win+L dok Ratluk ne dođe posle Prvog stola; `LOOKMENU` | Ratluk je poslednji izgled na oba mesta; Dijana kaže *Ratluk: ružičasto i pistać, sjajno.* |
| 4 | `PRIRUCNIK PERO` | spisak tastera sada ima Ctrl+T, Ctrl+N, Ctrl+P, F7 i desni klik |

Isto kao lista: 1) Ratluk uključen; 2) okrugla dugmad rade; 3) Win+L i LOOKMENU; 4) tasteri Pera u priručniku.

## 4ej. Prozori pamte mesto, Win+Space zna glagole (26. decembar 2026, runda 62)

Oko 2 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `TESTER PROZOR`, povuci prozor za naslov gore levo, Esc, pa opet `TESTER PROZOR` | prozor se otvara gde si ga ostavio (slika) |
| 2 | `PROZOR MESTA ZABORAVI`, Esc u Testeru, `TESTER PROZOR` | prozor je opet na uobičajenom mestu |
| 3 | `PROZOR MESTA NE`, pa opet red 1; `PROZOR MESTA DA` | dok je isključeno uvek se otvara na uobičajenom mestu; Podešavanja › Meniji imaju prekidač |
| 4 | Win+Space, ukucaj `napisi pismo`, Enter | prvi red kaže *Za to: … (DO napisi pismo)* pre ostalih rezultata |

Isto kao spisak: 1) mesto se pamti; 2) ZABORAVI; 3) NE i DA; 4) Win+Space sa glagolom.

## 4ei. Probaj pre klika, dugo držanje i pravilo od 100 ms (26. decembar 2026, runda 61)

Oko 3 minuta mišem.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Traka menija › Prikaz › Izgled, pokaži na *Izgled › Starke* bez klika | sto odmah postaje Starke (slika); skloni pokazivač (ili zatvori meni) i stari izgled se vraća |
| 2 | Isto, pa klikni *Izgled › Starke* | Starke ostaje; Neo DOS pokazuje `setenv save look starke` |
| 3 | `LOOKMENU`, pokaži na nekoliko izgleda u biraču, pa skloni pokazivač sa spiska | svaki izgled se vidi dok pokazuješ na njega; van spiska se vraća stari; klik zadržava jedan |
| 4 | Drži levo dugme mirno na praznom delu stola oko sekund | otvara se meni stola na desni klik, tamo gde držiš (slika) |
| 5 | `GESTOVI` | tabela od osam radnji sa mišem, tasterima i dodirom; *Dugo držanje* kaže da radi |
| 6 | `GESTOVI DRZI OFF`, pa opet red 4; zatim `GESTOVI DRZI ON` | dok je isključeno nema menija; vraća se kad uključiš |
| 7 | Klikći po stolu minut (meniji, prozori), pa `BRZINA ODZIV` | obaveštenje *ANSWER n clicks: average … ms, slowest … ms, over 100 ms …*; zapiši brojeve |
| 8 | `MENU SET PREVIEW OFF`, pa opet red 1; zatim `MENU SET PREVIEW ON` | dok je isključeno nema pregleda; Podešavanja › Izgled imaju isti prekidač |

Isto kao spisak: 1) pokaži na izgled u meniju Prikaz; 2) klik ga zadržava; 3) birač; 4) dugo držanje na stolu; 5) GESTOVI; 6) DRZI OFF i ON; 7) brojevi BRZINA ODZIV; 8) prekidač pregleda.

## 4eh. Zadaci za test kao lista u prozoru (25. decembar 2026, runda 60)

Oko 3 minuta mišem.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Traka menija › Pomoć › Testiranje › *Zadaci za test (lista)* | prozor *Tester*: dugmad gore, redovi sa kućicom, brojem, oznakom i zadatkom; izabran je prvi otvoreni zadatak; ispod ceo *Probaj* i *Očekuj* (slika) |
| 2 | Pritisni P, pa F | kućica pozeleni, pa sledeća pocrveni; izbor ide dalje |
| 3 | Pritisni C, ukucaj par reči, Enter | *Komentar sačuvan.*; komentar se vidi ispod zadatka i `*` na kraju reda |
| 4 | Klikni kućicu nekoliko puta | otvoren › prošao › pao › preskočen › otvoren |
| 5 | Pritisni O | ostaju samo otvoreni zadaci; O opet pokazuje sve |
| 6 | Pritisni F1, pa bilo koji taster | pomoć samog prozora, pa nazad na listu |
| 7 | Pritisni R, ukucaj `proba`, Enter | *Prijava greške je upisana*; `DIR USB0:` (ili DH0:) pokazuje neo-bug-report.md |
| 8 | Pritisni E, Esc, pa `TESTER TASKS 1` | upisani tester-results.txt i .md; Neo DOS pokazuje iste oznake |

Isto kao spisak: 1) prozor; 2) P i F; 3) komentar; 4) klikovi na kućicu; 5) samo otvoreni; 6) F1; 7) prijava greške; 8) izvoz i iste oznake u Neo DOS-u.

## 4eg. Traka stanja i pravila za Danas (25. decembar 2026, runda 59)

Oko 3 minuta; Neo instaliran na disk; za redove 3 i 4 stavi Prikaz › Efekti › Puno.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `SVETLA` | *Traka stanja: ugašeno (sve je mirno)* i *Ništa ne čeka*, ili spisak razloga (na punom disku *skoro pun*) |
| 2 | `DANAS DODAJ plati kiriju do 20.12.`, `DANAS DODAJ pozovi mamu`, pa `DANAS` | zadatak za kiriju prvi sa *(kasni)*; na kraju *Menjano danas* nabraja današnje fajlove |
| 3 | `SVETLA` sa efektima Puno | tanka plava linija odmah ispod trake menija (slika); `[~] Otvorenih zadataka za danas: 2` |
| 4 | Klikni tanku liniju | Neo DOS dođe napred i pokrene `lights` |
| 5 | Napravi fajl `kirija-beleska.txt` (`ECHO x > DH0:kirija-beleska.txt`, pa `TYPE DH0:kirija-beleska.txt`), pa `DANAS` | ispod zadatka za kiriju: *možda uz: DH0:kirija-beleska.txt* |
| 6 | `DANAS PRAVILA`, pa `DANAS PRAVILA 2 OFF` i `DANAS` | tri pravila sa ON; posle OFF red *možda uz* nestane |
| 7 | `DANAS GOTOVO 1`, `DANAS GOTOVO 1`, pa `SVETLA` | *Svi današnji zadaci su gotovi*; sa Puno zelena linija |
| 8 | Traka menija › Programi › Pisanje i brojevi › *Danas*, *Kursevi*, *Traka stanja* | Neo DOS pokrene `today`, `rate`, `lights` |

Isto kao spisak: 1) SVETLA; 2) zadatak koji kasni i Menjano danas; 3) plava linija; 4) klik na nju; 5) možda uz; 6) DANAS PRAVILA; 7) zeleno kad je sve gotovo; 8) tri stavke menija.

## 4ef. Računanje, jedinice i Danas (25. decembar 2026, runda 58)

Oko 3 minuta u Neo DOS-u; Neo instaliran na disk (DH0: mora da može da se piše).

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `RACUNAJ 15 % od 2400`, pa `RACUNAJ 10/4` i `RACUNAJ 2^10` | *360*, *2,5* (na engleskom stolu *2.5*), *1024* |
| 2 | `PRETVORI 5 inca U cm`, pa `PRETVORI 72 F U C` | *5 in = 12,7 cm*, *72 °F = 22,2222 °C* |
| 3 | `PRETVORI 10 EUR U RSD` | *Nema kursa za EUR* i kako da ga upišeš; ništa se ne skida sa mreže |
| 4 | `KURS EUR 117,2`, pa `PRETVORI 10 EUR U RSD` i `KURS` | *10 EUR = 1172 RSD*, pa spisak sa tvojim kursom |
| 5 | Win+Space, ukucaj `2+2*3`, Enter | *= 8 (u isečcima)*; Ctrl+V u Peru ubaci 8 |
| 6 | `DANAS DODAJ pozovi banku SA DH0:Documents/proba.md`, `DANAS DODAJ kupi hleb`, `DANAS ZAKAČI 2` | `DANAS` pokaže datum, *kupi hleb* zakačeno na vrhu, zadatak za banku sa fajlom i skorašnji rad (slika) |
| 7 | `DANAS OTVORI 2` | Pero otvori proba.md |
| 8 | `DANAS GOTOVO 1`, pa `DANAS OČISTI`; restart i opet `DANAS` | gotov zadatak nestane; ostali su tu i posle restarta |

Isto kao spisak: 1) RACUNAJ sa %, decimalama i ^; 2) PRETVORI jedinice; 3) nema kursa; 4) KURS i novac; 5) račun u Win+Space; 6) DANAS sa zadacima; 7) DANAS OTVORI; 8) GOTOVO, OČISTI i restart.

## 4ee. Svi prozori odjednom (25. decembar 2026, runda 57)

Oko 2 minuta na stolu; prvo otvori dva ili tri programa (Pero, Gramofon, Neo DOS).

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Win+Tab | sto se zatamni i svaki prozor se pokaže umanjen u mreži, sa imenom ispod; jedan je uokviren (slika) |
| 2 | Ponovo Win+Tab, pa Win+strelice | okvir pređe na sledeći prozor, pa levo, desno, gore i dole |
| 3 | Win+Enter | uokvireni prozor dođe napred i pregled se zatvori |
| 4 | Win+Tab, pa klik na sličicu | taj prozor dođe napred |
| 5 | Win+Tab, pa sam Win taster | pregled se zatvori, ništa drugo se ne menja |
| 6 | Alt+Tab | odmah sledeći prozor, bez pregleda (brza promena) |
| 7 | Traka menija › Prozor › *Svi prozori (Win+Tab)* | Neo DOS pokaže `windows all` i pregled se otvori |

Isto kao spisak: 1) Win+Tab; 2) Win+Tab i Win+strelice; 3) Win+Enter; 4) klik; 5) sam Win taster; 6) Alt+Tab; 7) Prozor › Svi prozori.

## 4ed. Pero mišem: dugmad, Otvori i Sačuvaj kao (25. decembar 2026, runda 56)

Oko 3 minuta; Neo instaliran na disk (DH0: mora da može da se piše).

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Neo meni › Programi › *Pero (piši)* | prozor ima traku dugmadi gore: Otvori, Sačuvaj, Kao…, B, Link, Znak, Nađi, Izvoz, Vrati, Ponovi, ? (slika) |
| 2 | Otkucaj par reči | *Sačuvaj* postane plavo; klikni ga i vrati se |
| 3 | Klikni *Otvori* | okvir sa dokumentima iz fascikle (.md, .txt, .html); strelice biraju, klik otvara u istom prozoru |
| 4 | Klikni *Kao…*, otkucaj `proba`, Enter | donja linija pokaže `proba.md`; u Neo DOS-u `DIR DH0:Documents/` ga pokaže |
| 5 | Označi reč pa klikni *B*, zatim *Vrati* | `**` oko reči, pa opet nestane |

Isto kao spisak: 1) traka dugmadi; 2) Sačuvaj svetli; 3) Otvori; 4) Kao… proba; 5) B i Vrati.

## 4ec. Snap: polovine, četvrtine i rasporedi (25. decembar 2026, runda 55)

Oko 3 minuta na stolu.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Klikni prozor Neo DOS-a, pa Win+levo | zauzme levu polovinu stola (slika) |
| 2 | Win+gore, pa Win+desno | gornja leva četvrtina, pa gornja desna |
| 3 | Win+dole, pa dvaput Win+gore | desna polovina, gornja desna četvrtina, pa ceo sto |
| 4 | Win+dole | nazad gde je bio i kolik je bio |
| 5 | Traka menija › Prozor › *Raspored: četiri četvrtine* | Neo DOS pokaže `window layout four`; prozori napred zauzmu četvrtine |
| 6 | `PROZOR UZ DESNO`, pa `PROZOR UZ NAZAD` | desna polovina, pa nazad |

Isto kao spisak: 1) Win+levo; 2) Win+gore i Win+desno; 3) Win+dole i dvaput Win+gore; 4) Win+dole nazad; 5) Prozor › Raspored: četiri četvrtine; 6) PROZOR UZ DESNO i NAZAD.

## 4eb. Meniji koji uče, bez skrivanja (25. decembar 2026, runda 54)

Oko 3 minuta na stolu.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Neo › Računar › Ovaj računar, dvaput | pokrene se svaki put |
| 2 | Ponovo otvori meni Neo | na vrhu *Omiljeno · složeno za tebe* sa *Ovaj računar*, pa *Uobičajen red (meniji ne uče)*, pa *Sve, uobičajenim redom*: svaka stavka i dalje na svom mestu (slika) |
| 3 | Klikni *Uobičajen red* | Neo DOS pokaže `menus learn off`; meni je kao uvek |
| 4 | `MENIJI UCI DA`, pa `MENIJI ISPOCETKA` | učenje se vraća, omiljeno kreće iznova |

Isto kao spisak: 1) Ovaj računar dvaput; 2) meni Neo; 3) Uobičajen red; 4) MENIJI UCI DA i MENIJI ISPOCETKA.

## 4ea. Nazad gde si stao posle nestanka struje (25. decembar 2026, runda 53)

**Zapiši BitLocker ključ pre testa.** Oko 4 minuta; Neo instaliran na disk (DH0: mora da se može pisati).

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `PERO OTVORI DH0:proba.md`, otkucaj par reči, sačekaj 10 sekundi | ništa se ne vidi; tekst se čuva pored fajla |
| 2 | Izvuci struju (ili drži dugme za napajanje) bez čuvanja | PC se gasi |
| 3 | Pokreni Neo ponovo | *Left open last time: 1 documents. SESSION BACK …* (slika) |
| 4 | `SESIJA` | *DH0:proba.md (cursor at byte …)* |
| 5 | `SESIJA NAZAD` | Pero se otvara sa rečima koje si kucao i kaže *Brought back text that was not saved* (slika) |
| 6 | Esc, pa `TYPE DH0:proba.md` | reči su u fajlu; `SESIJA` kaže da je prazna |

Isto kao spisak: 1) PERO OTVORI i kucanje; 2) gašenje; 3) red pri startu; 4) SESIJA; 5) SESIJA NAZAD; 6) Esc i TYPE.

## 4dz. Uradi… i poništavanje umesto pitanja (25. decembar 2026, runda 52)

Oko 3 minuta u Neo DOS-u.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `URADI napiši pismo` | *Opening Quill, a new letter (QUILL LETTER)*, pa Pero pravi `pismo.md` |
| 2 | `DO play music` | otvara se Gramofon |
| 3 | `URADI nađi recept` | pokreće se *FIND ALL recept* |
| 4 | `URADI` | spisak od 22 stvari koje zna |
| 5 | `PITANJA` | 6 redova: 4 zadržana (diskovi), 2 zamenjena poništavanjem |
| 6 | `ECHO a > DH0:progdata/probe/x.txt`, pa `PROGDATA REMOVE probe`, pa `UNDO` | bez pitanja; *Moved 1 files … to the Bin*, pa UNDO vraća |

Isto kao spisak: 1) URADI napiši pismo; 2) DO play music; 3) URADI nađi recept; 4) URADI; 5) PITANJA; 6) PROGDATA REMOVE i UNDO.

## 4dy. Realtek LAN (25. decembar 2026, runda 51)

**Zapiši BitLocker ključ pre testa.** Oko 3 minuta, na PC-ju ili kartici sa Realtek RTL8111/8168 (1 GbE) ili RTL8125 (2,5 GbE) priključkom i kablom do rutera. WRX80 nema Realtek LAN; može bilo koji drugi PC koji ga ima.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `NET` | *LAN: 10ec:8168 Realtek RTL8111/8168 1 GbE* (ili *10ec:8125 … 2.5 GbE*) *, MAC …, link up, 1000 Mb/s* (ili 2500) *, address …* (slika) |
| 2 | `NET PING` | *Reply from <gateway>* |
| 3 | `DRIVERS MAP` | red za Realtek kaže *Fortress drajver* |
| 4 | Ako 1 kaže *no link* ili nema adrese | slika `NET` i `BOOTLOG` (potraži *LAN*); model čipa iz Windows Device Manager-a pomaže |

Isto kao spisak: 1) NET; 2) NET PING; 3) DRIVERS MAP; 4) slike ako ne radi.

## 4dx. Brzi USB diskovi preko UAS-a (25. decembar 2026, runda 50)

**Zapiši BitLocker ključ pre testa.** Oko 5 minuta, sa USB 3 diskom ili brzim stikom (većina SSD-ova u USB kućištu i noviji stikovi govore UAS) u plavom USB 3 priključku.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `USB` | red tvog diska kaže *(mass storage, UAS)* ili *(mass storage, Bulk-Only)*; red *Disks set up over UAS since start: 1* kad je UAS korišćen (slika) |
| 2 | `BOOTLOG`, potraži *stick* | *stick "…", … blocks …, over UAS (USB 3 streams)*; ili *UAS did not work (…); Bulk-Only instead* sa razlogom (slika u oba slučaja) |
| 3 | `USB BRZINA` | *USB0: <ime>, NNN MB/s (16 MiB za NN ms), UAS sa USB 3 tokovima* (slika; broj kaže koliko su brzi tvoj priključak i disk) |
| 4 | `DIR USB0:` i kopiraj fajl na njega, pa ga otvori na Windows-u | fajl je ceo |
| 5 | Restartuj sa `neo.uas=off` dodatim u start liniju (GRUB: E), pa `USB BRZINA` | isti disk sada kaže *Bulk-Only (stari način)*; uporedi MB/s |

Isto kao spisak: 1) USB; 2) BOOTLOG red stick; 3) USB BRZINA; 4) kopiranje i provera na Windows-u; 5) neo.uas=off i ponovo USB BRZINA.

## 4dw. Radni sto na 125 i 150 % (25. decembar 2026, runda 49)

**Zapiši BitLocker ključ pre testa.** Oko 5 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `VELICINA` (ili `SCALE`) | *Veličina radnog stola: 100 %* i izbori 100, 125, 150, 175, 200 |
| 2 | `VELICINA 125` | sve poraste za četvrtinu; tekst Neo DOS-a, Trake i menija ima ravnomerne poteze (nijedno slovo deblje od suseda); slika |
| 3 | `VELICINA 150` | sto je 1280 x 720 nacrtan na ceo ekran 1920 x 1080; tekst malo mekan na ivicama ali ravnomeran; slika |
| 4 | Traka menija › Podešavanja › *Ekran i napajanje*, padajuća lista *Veličina*, izaberi 100 % | vraća se ceo sto |
| 5 | `VELICINA 150`, pa restart | Neo se ponovo pokrene na 150 % (čuva se u ENVARC:access) |
| 6 | Traka menija › Podešavanja › Ekran › *Veličina (100, 125, 150 %)* | Neo DOS pokaže `SCALE` |

Isto kao spisak: 1) VELICINA; 2) VELICINA 125; 3) VELICINA 150; 4) Podešavanja › Ekran i napajanje › Veličina; 5) čuva se posle restarta; 6) stavka menija.

## 4dv. LAN tvoje ploče: Marvell AQC113 (25. decembar 2026, runda 48)

**Zapiši BitLocker ključ pre testa.** Oko 5 minuta, sa mrežnim kablom u 10 GbE priključku ploče. **Ovaj drajver je napisan iz činjenica o registrima kartice i nikad nije radio na pravoj kartici** (QEMU nema takvu karticu): svaki red koji ispiše pomaže, i greška.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `BOOTLOG`, potraži red koji počinje sa *LAN:* | *LAN: 1d6a:… Marvell AQtion AQC113 10 GbE at …, MAC …, link up, 1000 (ili 2500, 10000) Mb/s, card firmware x.y.z*; ili *not set up (…)* sa razlogom (slika u oba slučaja) |
| 2 | `NET` | isti red sa *address 192.168.…/24, gateway …, DNS … (DHCP)*; ili *DHCP: …* sa razlogom (slika) |
| 3 | `NET PING` | odgovor tvog rutera sa vremenom u ms; ili razlog (slika) |
| 4 | Izvuci kabl, sačekaj 5 sekundi, vrati ga, pa `NET` | ponovo red sa vezom (slika) |

Isto kao spisak: 1) BOOTLOG red *LAN:*; 2) NET; 3) NET PING; 4) kabl napolje i nazad, pa NET.

## 4du. Test mašina, prvi deo: miš, svi NVMe diskovi, AVX (25. decembar 2026, runda 48)

**Zapiši BitLocker ključ pre testa.** Oko 5 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Brzo klikći po menijima i pomeraj miš minut, pa otkucaj `USB` | miš se nikad ne zaustavi; ako se vidi red *Events found without an interrupt: N*, izgubljeni prekidi su uhvaćeni (pošalji sliku) |
| 2 | `DISKOVI` | svaki M.2 disk po imenu i veličini; onaj koji Neo koristi kaže *Neo ga koristi kao DH0:*, Windows disk kaže *Neo ga čita* |
| 3 | `DISKOVI BRZINA` | dva broja u MB/s, *jedna komanda za drugom* i *više komandi odjednom*; drugi je veći (pošalji sliku) |
| 4 | `PROFILE` | red *Registers kept per program: x87, SSE, AVX (XSAVE, step 502)* (Threadripper ima AVX2, nema AVX-512) |
| 5 | `BENCH 25D` | *SSE registri sačuvani pri smeni zadataka: da* i *AVX registri sačuvani pri smeni zadataka: da* |

Isto kao spisak: 1) miš i `USB`; 2) DISKOVI; 3) DISKOVI BRZINA; 4) PROFILE; 5) BENCH 25D.

## 4dt. Meni na desni klik u svakom programu (25. decembar 2026, runda 47)

**Zapiši BitLocker ključ pre testa.** Oko 5 minuta, mišem.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | U Quill-u napiši `neznam predhodno`, desni klik na `neznam` | zaobljen meni sa senkom; *Ispravi ovu reč F7* je crno, *Iseci* i *Kopiraj* sivo; svaka stavka pokazuje svoj taster |
| 2 | Klikni *Ispravi ovu reč* | postane `ne znam`; poruka *Ispravljeno (F7)* |
| 3 | Označi reč Shift+strelicama, desni klik na nju, pa *Kopiraj*; desni klik drugde, *Nalepi* | reč se kopira i ubaci |
| 4 | Otvori meni opet, koristi strelice i Enter; pa ga otvori i pritisni Esc | strelice pale stavke, Enter radi jednu; Esc zatvara samo meni, Quill ostaje |
| 5 | U Gramofonu desni klik na pesmu, pa *Pusti izabranu* | pesma je izabrana i svira |
| 6 | U NeoFilm-u desni klik na klip, pa na vremensku liniju | meni klipa (Na traku, Naslov, Vodič...), pa meni linije (Seci ovde, Izbaci deo, Pusti...) |
| 7 | Desni klik u Neo DOS-u, pa *Kratka pomoć* | Kopiraj red, Nalepi, Opet poslednja, Kratka pomoć, Šta sad?; HELP SHORT se izvrši |
| 8 | Desni klik na pločicu Sat, pa *Sat sa ciframa*; na pločicu Merač, pa *Domar* | sat se promeni; otvori se Domar |
| 9 | Stavi pokazivač u Quill i pritisni taster Menu (ili Shift+F10) | isti meni Quill-a otvori se gde je pokazivač |

Isto kao lista: 1) meni u Quill-u; 2) Ispravi ovu reč; 3) Kopiraj i Nalepi; 4) strelice, Enter, Esc; 5) Gramofon; 6) NeoFilm; 7) Neo DOS; 8) pločice Sat i Merač; 9) taster Menu.

## 4ds. Popravke sa tvojih S-178 slika i alati za stranu u Quill-u (25. decembar 2026, runda 46, drugi deo)

**Zapiši BitLocker ključ pre testa.** Oko 5 minuta. Zvuk preko USB zvučnog čipa ploče (ASRock 26ce:0a05) ovde je proveren samo čitanjem koda: QEMU nema takav čip.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `SOUND CARDS`, pa `SOUND TEST` sa zvučnicima na zadnjem line out-u | USB zvuk ploče (26ce:0a05) je na spisku kao karta koja svira; čuješ probni ton. Ako ne: `HW USB` i `BOOTLOG sound`, slika |
| 2 | Klik na X na Neo DOS-u | prozor se zatvori i njegovo dugme nestane sa Trake; Dijana kaže da ga Neo meni › Neo DOS opet otvara |
| 3 | Neo meni › *Neo DOS* | prozor se vrati, sa svim što je bilo u njemu |
| 4 | Brzo klikći po svim menijima gore pola minuta | ništa se ne zamrzne; ako se zamrzne, reci koji meni je bio otvoren i da li je stao miš ili tastatura |
| 5 | U Quill-u: Ctrl+P, pa 1 | mali spisak od deset znakova („ ” – — … € № ° × ©); 1 upiše „ |
| 6 | U Quill-u sa redovima `# Naslov`: Ctrl+T | *Sadržaj* sa svim naslovima stane na mesto kursora |
| 7 | U Quill-u: Ctrl+N | oznaka fusnote `[^1]` na kursoru i `[^1]: ` na kraju za njen tekst |
| 8 | U prozoru Dobrodošli štikliraj *Ne prikazuj na startu*, pa Neo meni › Ponovo pokreni Neo | prozor Dobrodošli ne dolazi; `TOUR WELCOME ON` ga vraća na sledećem startu (obilazak Prvi koraci ima svoju kućicu) |

Isto kao lista: 1) USB zvuk ploče; 2) X zatvara Neo DOS; 3) Neo meni ga vraća; 4) meniji se ne zamrzavaju; 5) znakovi Ctrl+P; 6) sadržaj Ctrl+T; 7) fusnota Ctrl+N; 8) prozor Dobrodošli samo kad hoćeš.

## 4dr. MorphOS runda, prvi deo: TAR i Amiga diskete kao fascikle, Kopiraj link, pravopis u Quill-u (25. decembar 2026, runda 46)

**Zapiši BitLocker ključ pre testa.** Oko 5 minuta. Treba ti stik sa `.tar` fajlom i Amiga slikom diskete `.adf` (Workbench ili bilo koja igra).

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `DIR USB0:<fajl>.tar/`, pa `TYPE USB0:<fajl>.tar/<tekst unutra>` | fajlovi i fascikle arhive kao fioka; tekst ispisan |
| 2 | `DIR USB0:<disk>.adf/`, pa `DIR USB0:<disk>.adf/S` i `TYPE USB0:<disk>.adf/S/Startup-Sequence` | *Disketa <ime> (OFS ili FFS)*, fajlovi; Amiga skripta za start ispisana (slika) |
| 3 | `LINK COPY PREFS sound`, pa Ctrl+V u polju za tekst | `neo:prefs/sound`; link je u ostavi |
| 4 | U Quill-u napiši `neznam predhodno`, pogledaj reči | crvene tačkice ispod obe |
| 5 | Stavi kursor u `neznam` i pritisni F7 | postaje `ne znam`; poruka *Ispravljeno (F7)* |

Isto kao spisak: 1) tar kao fascikla; 2) Amiga disketa kao fascikla; 3) Kopiraj link; 4) crvene tačkice; 5) F7.

## 4dq. Ideje iz GEOS-a: albumi isečaka, pomoćni programi, spajanje pošte, tvoj nivo (25. decembar 2026, runda 45)

Za osvežavanje posle S-178. **Zapiši BitLocker ključ pre testa.** Oko 5 minuta, u Neo DOS-u.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `ISECCI ALBUM ADD Recepti Sarma`, pa `ISECCI ALBUM ADD Recepti Gibanica`, pa `ISECCI ALBUM` | `Album Recepti sada ima strana: 2.`; spisak pokazuje Recepti sa 2 strane |
| 2 | `ISECCI ALBUM Recepti 2`, pa `ISECCI ALBUM PICK Recepti 1` i Ctrl+V u polju za tekst | strana 2/2 pokazuje Gibanica; Ctrl+V kuca Sarma |
| 3 | Restart, `ISECCI ALBUM Recepti` | album je i dalje tu (DH0:system/albums.list) |
| 4 | `POMOCNI`, pa `POMOCNI kalkulator 2+3`; Neo meni › Alati › Pomoćni programi | spisak od sedam; 5; isti spisak iz menija |
| 5 | Napravi tabelu `DH0:a.csv` (zaglavlje `ime,prezime,ulica,postanski broj,mesto`) i pismo `DH0:p.txt` sa `Dragi {ime}`; `SPOJI DH0:p.txt WITH DH0:a.csv`, `TYPE DH0:p-1.txt` | jedno pismo po redu, ime upisano |
| 6 | `SPOJI NALEPNICE DH0:a.csv TO DH0:nalepnice.txt`, `TYPE DH0:nalepnice.txt` | nalepnice po redu Pošte Srbije: ime, ulica, poštanski broj i mesto |
| 7 | `NIVO KORISNIK POCETNIK`, pa `PREFS`, pa `NIVO KORISNIK SREDNJI` | Početnik pokazuje dvanaest naredbi za početak; PREFS bez stručnih redova; nazad na obično |

Isto kao spisak: 1) albumi; 2) listanje i uzimanje; 3) ostaje posle restarta; 4) pomoćni programi; 5) spajanje pošte; 6) nalepnice; 7) korisnički nivo.

## 4dp. Eye candy bez 3D drajvera i VU metar u Gramofonu (25. decembar 2026, runda 44)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 5 minuta, na stolu.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `EFFECTS CALM`, pogledaj donju desnu ivicu prozora | meka senka koja zatamnjuje ono ispod, a ne ravna siva traka (slika) |
| 2 | `EFFECTS FULL`, otvori dva prozora | dublja senka; prozor iza je malo tamniji |
| 3 | `NOCNO 2`, pa `NOCNO OFF` | ceo ekran topliji (manje plave), pa normalan; i Traka |
| 4 | `LUPA 2`, pređi mišem preko sitnog teksta, pa `LUPA OFF` | uokvirena lupa pored strelice pokazuje mesto dva puta veće i prati je |
| 5 | `CRT ON`, pa `CRT OFF` | Neo DOS prozor dobija linije i zeleni sjaj, ostali prozori ne |
| 6 | Otvori Gramofon, pusti pesmu | vreme na preklopnim karticama desno od trake; igla VU metra se pomera uz muziku |
| 7 | Restart (topli) | noćno svetlo, lupa i CRT se vraćaju kako si ih ostavio |

Isto kao spisak: 1) senke sa providnošću; 2) Puno zatamnjuje prozore iza; 3) noćno svetlo; 4) lupa; 5) CRT na Neo DOS-u; 6) preklopne kartice i VU u Gramofonu; 7) ostaje posle restarta.

## 4do. Gramofon u svom prozoru, režim Disk (25. decembar 2026, runda 43)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 5 minuta, na stolu, sa zvukom preko HDMI-ja ili zvučnika.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Kopiraj dva ili tri WAV fajla (muzika, bilo koja brzina) u `DH0:Music/` (sa stika: `COPY USB0:<fajl>.wav DH0:Music/`) | fajlovi su tu (`DIR DH0:Music/`) |
| 2 | Traka menija › Programi › Gramofon › *Gramofon · Disk (prozor)* | prozor sa diskom levo i pesmama sa dužinama desno (slika) |
| 3 | Strelica dole, Enter | muzika svira; oznaka na disku se vrti, traka i vreme idu |
| 4 | Razmak, sačekaj, Razmak | muzika staje odmah, pa nastavlja sa istog mesta |
| 5 | N, pa strelica desno dva puta | sledeća pesma; pa 10 sekundi napred |
| 6 | Klik na *N sled. >\|* i *[] S stop* | sledeća pesma; pa staje |
| 7 | F1, Esc, pa F2, Esc | kratka pomoć, pa priručnik preko prozora; Esc zatvara samo njih |
| 8 | Pusti pesmu, sačekaj 20 s, Esc; otvori Gramofon opet, Enter | nastavlja od otprilike iste sekunde |
| 9 | `GRAMOFON SKIN CD32`, otvori ga opet | plave i zlatne boje |

Isto kao spisak: 1) WAV fajlovi u DH0:Music/; 2) prozor iz menija; 3) Enter pušta; 4) Razmak odmah pauzira; 5) N i strelice; 6) dugmad; 7) F1 i F2; 8) mesto se pamti; 9) koža.

## 4dn. Priručnik u Peru i NeoFilm-u (25. decembar 2026, runda 42)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 3 minuta, na radnom stolu.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Otvori NeoFilm, pritisni F2 | poglavlje preko prozora: *Vodič za korisnika*, pa lekcija; dole red *1-19 / 50* (slika) |
| 2 | Nekoliko puta strelica dole, pa Razmak | tekst ide za red, pa za stranu |
| 3 | Esc | zatvara se samo priručnik; NeoFilm ostaje otvoren |
| 4 | Otvori Pero (Programi › Pero), pa traka menija › Pomoć › *Priručnik ovog programa (F2)* | poglavlje Pera: vodič, referenca, lekcija |
| 5 | Opet F2 | priručnik se zatvara |

Isto kao spisak: 1) F2 u NeoFilm-u; 2) pomeranje; 3) Esc zatvara samo priručnik; 4) stavka menija Pomoć u Peru; 5) F2 zatvara.

## 4dm. Dugmad NeoFilm-a i procesor (25. decembar 2026, runda 41)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 3 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `FILM ENGINE` | red *Procesor: 24 jezgara, izvoz dobija 23 (jedno ostaje stolu); AVX2 da, AVX-512 ne* (Threadripper 3945WX ima 12 jezgara i 24 niti; zapiši šta piše) |
| 2 | Otvori NeoFilm, Tab | dugmad ispod prikaza: S seci, Del izbaci, Razmak pusti, T naslov, G vodič, Ctrl+E izvoz (slika) |
| 3 | Klikni *Razmak pusti*, pa *S seci* na videu | glava ide; video je isečen gde je stala |
| 4 | Klikni *Ctrl+E izvoz*, Esc, `TYPE DH0:Videos/film.render.sh` | `real_time=-` sa brojem iz reda 1 |

Isto kao spisak: 1) jezgra i vektori; 2) dugmad; 3) dugmad puštaju i seku; 4) sva jezgra osim jednog u redu za izvoz.

## 4dl. Naslovi i miš u NeoFilm-u (25. decembar 2026, runda 40)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 5 minuta, na radnom stolu.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `VIDEO TITLE` | šest vrsta, poslednja *vhs Yugo VHS* |
| 2 | `VIDEO TITLE VHS CIR Leto u Beogradu`, pa `TYPE DH0:Videos/titles/vhs-cir-leto-u-beogradu.ass` | *Лето у Београду* ćirilicom i red *PLAY ▶* (slika) |
| 3 | `FILM LEVEL FULL`, otvori NeoFilm, pritisni T | pravljenje naslova sa 1 do 6 (slika) |
| 4 | 1, otkucaj *Srećna slava*, Enter | naslov ide u klipove i na T na mestu glave; prikaz ga pokazuje |
| 5 | T, 6, Tab, otkucaj *Ljubav*, Enter | drugi naslov, zapisan ćirilicom (`vhs-cir-ljubav.ass`) |
| 6 | Klikni na klip levo, pa na traku V oko 10 s | klip je izabran; glava skače na klik i izabrana je V |
| 7 | Po želji: na Windows-u pusti video sa .ass u mpv-u (`mpv video.mp4 --sub-file=…`) | žuta VHS slova dole levo i PLAY gore levo |

Isto kao spisak: 1) šest vrsta; 2) VHS ćirilicom; 3) T otvara pravljenje; 4) naslov na T; 5) ćirilica u prozoru; 6) miš; 7) mpv.

## 4dk. NeoFilm vodi i zna motor (25. decembar 2026, runda 39)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 6 minuta, na radnom stolu. Zadrži videe i WAV iz 4dj u `DH0:Videos/` i `DH0:Music/`.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `FILM ENGINE` | *NeoFilm video motor: Intel Arc B580*; dekodiranje oneVPL / VA-API, kodiranje oneVPL (QSV); *Izvoz: na Intel Arc B580, AV1* (slika) |
| 2 | `FILM ENGINE CPU`, pa `FILM ENGINE AUTO` | prvo FFmpeg i SVT-AV1 na procesoru, pa opet kartica |
| 3 | `FILM LEVEL GUIDED`, otvori NeoFilm | traka naslova piše *Vođeno* i *motor: Intel Arc B580, AV1*; birač vodiča 1, 2, 3 se otvara sam (slika) |
| 4 | 1 *Iseci dosadni deo*: prati narandžastu traku (Enter na video, Tab, strelice, S, strelice, S, Levo, Del) | traka sama ide dalje na svakom koraku; na kraju *Vodič je gotov. Bravo!* |
| 5 | G, 3 *Muzika ispod govora*: Enter na video, Enter na muziku, M | traka se završava; traka A piše *A-*; opet M vraća *A* |
| 6 | G, 2 *Dodaj naslov*: Tab, desna strelica dva puta, Tab, Enter na naslov, Tab, Razmak | naslov na T na 2 s, na prikazu dok glava prolazi; vodič se završava |
| 7 | Ctrl+E, Esc, pa `TYPE DH0:Videos/film.render.sh` i `TYPE DH0:Videos/film.mlt` | red za `melt` sa `vcodec=av1_qsv`; u .mlt filter `volume` sa gain 0.25 na *music* (kad je M uključen). Po želji: na Windows-u otvori .mlt u Shotcut-u i proveri da je muzika tiša |
| 8 | F1 | novi red *G vodič korak po korak; M stišava muziku ispod govora* |

Isto kao spisak: 1) FILM ENGINE na Arc-u; 2) CPU i nazad; 3) vođeni nivo otvara birač; 4) vodič 1; 5) vodič 3 i M; 6) vodič 2; 7) red za izvoz i filter jačine; 8) pomoć.

## 4dj. Sopstveni prozor NeoFilm-a (25. decembar 2026, runda 38)

Za update S-177. **Zapiši BitLocker ključ pre testa.** Oko 8 minuta, na radnom stolu. Prvo stavi jedan ili dva kratka videa u `DH0:Videos/` i WAV u `DH0:Music/` (COMEOVER WINDOWS ili USB fleš).

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `VIDEO TITLE SLAVA Srećna slava`, pa Neo meni › Programi › Slike i znanje › NeoFilm | taman prozor: levo klipovi sa dužinama, prikaz, trake V i A (slika) |
| 2 | Enter na video, Dole, Enter na muziku | delovi na V i A, dugi koliko klipovi |
| 3 | `FILM LEVEL FULL`, opet otvori NeoFilm, Enter na naslov | traka T sa naslovom; kad je glava na njemu, prikaz pokazuje *Srećna slava* |
| 4 | Tab, desna strelica pet puta, S; pa Del | video isečen na 5 s; Del izbacuje deo i praznina se zatvara; Ctrl+U ga vraća |
| 5 | F1, pa Esc | tasteri; Esc zatvara samo pomoć |
| 6 | Ctrl+E, zatvori sa Esc, pa `TYPE DH0:Videos/film.mlt` | poruka *Izvezeno*; fajl je MLT XML; otvori ga u Shotcut-u na Windows-u (kopiraj `DH0:Videos/` sa klipovima) |
| 7 | `FILM LOOK SIMPLE OFF`, otvori NeoFilm | svetle boje stola |

Isto kao spisak: 1) prozor; 2) klipovi na trakama; 3) traka naslova; 4) rez, izbacivanje, poništavanje; 5) pomoć; 6) izvoz za Shotcut; 7) običan izgled.

## 4di. Zvuk Arene 22 ima prednost (25. decembar 2026, runda 37)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 4 minuta, sa USB zvukom WRX80 (zvučnici ili slušalice).

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `ZVUKIGRE` | podešavanje i red *Igra ima prednost: …* |
| 2 | `ZVUKIGRE PROBA` | tri pucnja: levo, ispred, desno, sa USB zvuka |
| 3 | Igraj Arenu 22 minut; usput klikni menije i prozore koji imaju zvuk stola | zvuk igre nikad ne nestaje i ne secka zbog zvuka stola; zvuci stola ćute dok igra svira |
| 4 | Zatvori igru, sačekaj 2 s, `SOUND CHIME` | zvono opet svira |

Isto kao spisak: 1) red u ZVUKIGRE; 2) proba na USB-u; 3) zvuk igre prvi; 4) zvuci stola se vraćaju.

## 4dh. Soba crta brzim putem, SOBA CRTAJ (25. decembar 2026, runda 36)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 4 minuta, na radnom stolu i u Neo DOS-u.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `SOBA CRTAJ` | *Soba crta: SIMD (AUTO)*, pet načina (SOFT, FAST, SIMD, GLES, VULKAN; poslednja dva *još ne*) i *SIMD na ovom procesoru* |
| 2 | `SOBA`, pa brzo strelice levo i desno | plava pločica odmah prati, bez zaostalih plavih pločica i iscepanih predmeta (slika) |
| 3 | `SOBA CRTAJ SOFT`, `SOBA`, iste strelice | ista soba; na Threadripper-u razlika u brzini možda se ne vidi |
| 4 | `SOBA CRTAJ AUTO`, pa `BENCH ROOM` | redovi BENCH 25D i *Brza slika ista kao puna: da* |

Isto kao spisak: 1) SOBA CRTAJ; 2) izbor u Sobi se pomera čisto; 3) SOFT crta isto; 4) BENCH ROOM i provera.

## 4dg. SIMD put Sobe i SSE u programima (25. decembar 2026, runda 35)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 3 minuta, u Neo DOS-u.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `BENCH 25D` | tri reda: obično, *brzo, sprajtovi i kopija piksel po piksel*, *brzo, sprajtovi i SIMD kopija*, svaki sa slikama u sekundi i koliko puta brže od običnog (slika: brojevi Threadripper-a) |
| 2 | Pogledaj red *SIMD na ovom procesoru* | *SSE2 (AVX2 off)* na Threadripper-u (AVX2 se uključuje sa XSAVE, korak 502) |
| 3 | Pogledaj *SSE registri sačuvani pri smeni zadataka* | *da* |
| 4 | Koristi sto nekoliko minuta (prozori, Neo DOS, Soba) | ništa se ne zamrzava i ne pada (programi sada smeju da koriste SSE2; sistem čuva registre svakog) |

Isto kao spisak: 1) BENCH 25D tri brzine; 2) SIMD nivo; 3) SSE sačuvan; 4) sto ostaje miran.

## 4df. Pero: izvoz, naslovi, jako i link iz prozora (25. decembar 2026, runda 34)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 5 minuta, na radnom stolu.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | U Peru napiši `# Uvod`, red, `## Drugi deo`, red; pa Ctrl+O | okvir sa *Uvod* i, uvučeno, *Drugi deo*; Dole i Enter vode kursor tamo (slika) |
| 2 | Označi reč (Shift+strelice), Ctrl+B | `**` sa obe strane; kad kursor napusti red reč je plava |
| 3 | Označi reč, Ctrl+K, otkucaj adresu | `[reč](adresa)` sa kursorom u zagradi |
| 4 | Ctrl+E, pa P | okvir sa P, E, H; pa beleška *Izvezeno: PDF*; PDF je pored fajla (otvori ga na Windows-u) |
| 5 | Ctrl+E, pa E | .epub pored fajla |

Isto kao spisak: 1) naslovi; 2) jako; 3) link; 4) PDF; 5) EPUB.

## 4de. Pero: zamena, reči, miš, meni (25. decembar 2026, runda 33)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 5 minuta, na radnom stolu.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Traka menija › Programi › *Pero (piši)* | prozor Pera sa `Beleska.md` (prvi put prazan) |
| 2 | Otkucaj `mama i tata i baba`, pa Ctrl+F, otkucaj ` i `, Tab, otkucaj ` & `, Ctrl+A | tekst postaje *mama & tata & baba*; beleška *Zamenjeno: 2* (slika) |
| 3 | Ctrl+U | zamena se vraća u jednom koraku |
| 4 | Ctrl+Levo i Ctrl+Desno | kursor skače reč po reč |
| 5 | Klik u sred reči; Shift+klik dalje | kursor ide gde si kliknuo; Shift+klik označava do tamo |

Isto kao spisak: 1) Pero iz menija; 2) zameni sve; 3) poništi; 4) skokovi po rečima; 5) miš.

## 4dd. Pero: označi, kopiraj, poništi, traži (25. decembar 2026, runda 32)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 5 minuta, na radnom stolu.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `PERO OTVORI DH0:Documents/proba.md`, otkucaj `jedan dva tri`, pa tri puta Shift+Levo | *tri* je označeno svetloplavo (slika) |
| 2 | Ctrl+C, Home, Ctrl+V | *tri* je nalepljeno na početak; mala beleška kaže *Kopirano.* |
| 3 | Ctrl+U, pa Ctrl+R | nalepljeno nestaje (*Poništeno.*), pa se vraća (*Vraćeno.*) |
| 4 | Ctrl+F, otkucaj `dv`, Enter | žuti red za traženje; *dv* u *dva* je označeno; Esc završava traženje, prozor ostaje |
| 5 | Ctrl+A, pa otkucaj `x` | ceo tekst postaje *x*; Ctrl+U ga vraća |
| 6 | Ctrl+C na redu u Peru, pa Ctrl+V u Neo DOS-u | isti tekst u Neo DOS-u (jedna ostava) |

Isto kao spisak: 1) označi; 2) kopiraj i nalepi; 3) poništi i vrati; 4) traži; 5) označi sve i kucaj; 6) jedna ostava sa Neo DOS-om.

## 4dc. Soba 2.5D i BENCH 25D (25. decembar 2026, runda 31)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 10 minuta, na radnom stolu; prvo stavi nekoliko fajlova u DH0:Documents/ (.md, .jpg, .wav, video, fasciklu).

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Traka menija › Prikaz › Radna površina › *Soba 2.5D* (ili `SOBA` u Neo DOS-u) | prozor *Room*: dva zida, drveni pod, pirotski ćilim, sto sa Galaksijom; tvoji fajlovi kao predmeti (sveska, ram, ploča, rolna filma, kutija) (slika) |
| 2 | Strelice, pa klik na drugi predmet | plava pločica ispod izabranog; donji red kaže ime i vrstu |
| 3 | Izaberi svesku (.md ili .txt), Enter | ravan prozor Pera sa tekstom; Esc ga zatvara i Soba se vraća |
| 4 | Izaberi kutiju (fasciklu), Enter; pa Backspace | fascikla kao soba; Backspace vraća gore |
| 5 | F (ili Esc) | prozor se zatvara; Neo DOS kaže *Nazad na ravan sto* |
| 6 | `BENCH 25D SAVE`, pa `BENCH 25D` | *faza 1 (softver) … slika u sekundi (… ms po slici)*; drugi put piše *Ranije:* sa prvim rezultatom (slika: broj Threadripper-a) |
| 7 | `HELP SOBA`, `PRIRUCNIK SOBA`, `UCI SOBA` | kratka pomoć, poglavlje, tri koraka lekcije |

Dok je Soba otvorena Neo DOS je čeka. Isto kao spisak: 1) otvori Sobu; 2) biraj; 3) tekst u Peru i nazad; 4) fascikla i nazad gore; 5) F; 6) BENCH 25D; 7) pomoć, priručnik, lekcija.

## 4db. Prozor Pera, pomoć, priručnik i lekcija (25. decembar 2026, runda 30)

Za sledeći apdejt. **Zapiši BitLocker ključ pre testa.** Oko 10 minuta, na radnom stolu.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | U Neo DOS-u: `PERO OTVORI DH0:Documents/proba.md` (EN `QUILL OPEN`) | prozor *Quill*, prazan, dole *proba.md  Markdown  red 1  reči 0* |
| 2 | Otkucaj `# Moj dan`, Enter, `- **jutro** kafa`, Enter, `- veče`, pa nekoliko srpskih slova (č ć š ž đ) | tekst se pojavljuje; kad kursor napusti red oznake nestanu: naslov plav i podvučen, stavke sa tačkom, *jutro* plavo (slika) |
| 3 | Strelice, Home, End, Backspace | kursor se pomera; Backspace briše jedno slovo, i srpsko |
| 4 | F1 | okvir sa tasterima u prozoru; bilo koji taster ga zatvara |
| 5 | Esc | prozor se zatvara; Neo DOS kaže *Sačuvano* i broj reči; `TYPE DH0:Documents/proba.md` pokazuje tekst sa oznakama |
| 6 | `PERO IZVEZI DH0:Documents/proba.md PDF` | PDF pored njega (otvori ga na Windows-u) |
| 7 | `HELP PERO`, `PRIRUCNIK PERO` | kratka pomoć; poglavlje sa vodičem i referencom |
| 8 | `UCI PERO`, pa uradi svaki korak i otkucaj `UCI PERO PROVERI` | četiri koraka, *Odlično* posle svakog, *Ispod haube* na kraju |

Dok je prozor otvoren Neo DOS ga čeka. Isto kao spisak: 1) otvori; 2) piši, oznake skrivene; 3) tasteri za kursor; 4) F1; 5) Esc čuva; 6) PDF; 7) pomoć i priručnik; 8) lekcija.

## 4cz. Objekti Neo Kit-a u pravom prozoru (25. decembar 2026, runda 29)

Za sledeće osvežavanje. **Zapiši BitLocker ključ pre testa.** Oko 5 minuta, na radnom stolu.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | U Neo DOS-u: `UI OBRIŠI` (EN `UI CLEAR`), `UI NOVI check Zvuk`, `UI NOVI slider`, `UI SET 1 value 40`, `UI NOVI button U redu`, `UI PROZOR Probni` | prozor *Probni* sa *[ ] Zvuk*, plavom trakom na 40 % i dugmetom *U redu* (fotografija) |
| 2 | Klikni *Zvuk*, pa dva puta Tab i strelicu desno | *[x] Zvuk*; okvir klizača postaje plav i traka raste |
| 3 | Klikni *U redu* (ili Esc) | prozor se zatvara; Neo DOS kaže *Prozor je zatvoren*; `UI SPISAK` pokazuje nove vrednosti |
| 4 | `OPROGRAMU neodos PROZOR` (EN `ABOUT neodos WINDOW`) | prozor O programu za Neo DOS na stolu: ime, verzija, na čemu je zasnovan, licenca, autori, *Uputstvo*, *U redu* (fotografija) |

Dok je prozor otvoren, Neo DOS čeka na njega (kao dijalog). Isto kao spisak: 1) prozor od objekata; 2) klik, Tab, strelice; 3) U redu ili Esc ga zatvara; 4) O programu kao prozor.

## 4cy. HDMI zvuk i prekidač za izlaz zvuka (25. decembar 2026, runda 28)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 10 minuta, sa monitorom na HDMI-ju Arc karte (zvučnici monitora uključeni), zvučnicima na zelenom jacku pozadi i slušalicama napred.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `ZVUK IZLAZ` (EN `SOUND OUT`) | *Izlaz zvuka: ...* i svako USB podešavanje zvuka ploče sa tim kuda ide (zvučnici, slušalice); fotografija molim, ona kaže koje jackove ima Realtek most |
| 2 | `ZVUK IZLAZ SLUŠALICE`, pa `SOUND TEST` | *Zvuk prelazi na izabrani izlaz.*, pa zvonce u slušalicama |
| 3 | `ZVUK IZLAZ ZVUČNICI`, pa `SOUND TEST` | zvonce iz zvučnika |
| 4 | Win+A, klik na *Zvuk: slušalice*, pa *Zvuk: zvučnici* | isto kao 2 i 3, iz Brzog panela |
| 5 | `ZVUK IZLAZ HDMI`, pa `SOUND TEST` | *Zvuk ide na monitor preko HDMI-ja*, pa zvonce iz zvučnika monitora; ili *HDMI zvuk sa grafičke karte nije nađen*, i zvuk ostaje na zvučnicima |
| 6 | Restartuj Neo, pa `ZVUK IZLAZ` | izbor je i dalje tu (ENVARC:soundout) |
| 7 | `BOOTLOG sound` (ili `SOUND`) | redovi *HDMI sound: output A is HDMI ...*, *card 8086:e20b audio part on* i *codec 8086:281e (Intel HDMI)* na kontroleru 8086:e2f7, *Sound out: HDMI or DisplayPort (the monitor)*; fotografija molim, šta god piše |
| 8 | Samo ako se slika pokvarila na startu (crno, treperi): restart, u loaderu pritisni E i dodaj `neo.hdmi=off` | Neo se pokreće bez diranja karte; javi mi, sa fotografijom BOOTLOG sound |

Ako 2 ili 3 ne da zvuk ili SOUND kaže *output not moved*, pošalji BOOTLOG usb i fotografiju reda 1. Ako HDMI zakaže, zvučnici i prednji jack i dalje rade: `ZVUK IZLAZ ZVUČNICI` ili `SLUŠALICE`, a zvuk koji HDMI ne odsvira sam prelazi na USB kartu.

Isto kao spisak: 1) ZVUK IZLAZ; 2) slušalice; 3) zvučnici; 4) Brzi panel; 5) HDMI zvuk; 6) ostaje posle restarta; 7) fotografija BOOTLOG sound; 8) neo.hdmi=off samo ako se slika pokvarila.

## 4cw. Spiskovi, lampice, boje, VERSION biblioteke (24. decembar 2026, runda 26)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 5 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `UI CLEAR`, `UI NEW list`, `UI TEXT 0 Zemun|Čukarica|Banovo brdo|Ćirilica`, `UI SLOŽI 0`, `UI SHOW 20` | redovi *Banovo brdo, Čukarica, Ćirilica, Zemun*, `>` pred prvim, `^` u uglu (fotografija) |
| 2 | `UI DODAJ 0 Dorćol`, `UI POMERI 0 5 1`, `UI SLOŽI 0 DOLE` | posle pomeranja *Dorćol* je prvi; posle SLOŽI DOLE prvi je *Zemun* |
| 3 | `UI NEW colorpicker`, `UI BOJA 1 KILIM 1`, `UI KILIM` | *#A3201C*; osam boja ćilima sa srpskim imenima |
| 4 | `UI NEW lamp`, `UI TEXT 2 Mreža`, `UI SET 2 state 3`, `UI SHOW 20` | `(!) Mreža`, oblik a ne samo boja |
| 5 | `VERSION intuition.library`, pa `VER DOS` | *neo-ui.library 0.1.0 (i kao: intuition.library)*; VER DOS i dalje pokazuje Neo DOS 0.7 |

Isto kao spisak: 1) složi spisak; 2) dodaj, pomeri, složi nadole; 3) boje ćilima; 4) lampica sa oblikom; 5) VERSION biblioteke.

## 4cv. Jedan prozor O programu (24. decembar 2026, runda 27)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 2 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `OPROGRAMU neodos` (EN `ABOUT neodos`) | okvir: *Neo DOS · O programu*, red sa verzijom, na čemu je, licenca, autori i prevodioci, *Uputstvo*, dugme U redu (fotografija) |
| 2 | `LANG SR`, pa `OPROGRAMU talas` | isti prozor na srpskom za Talas |
| 3 | `OPROGRAMU nista` | *OPROGRAMU <program>; HELP PROGRAMS pokazuje koji postoje.* |

Isto kao spisak: 1) OPROGRAMU neodos; 2) isto za Talas; 3) nepoznato ime.
## 4da. Arena 22 sa zvukom i biblioteka 2.5D (25. decembar 2026, koraci 796 i 797)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 10 minuta. Na WRX80 sa Arc B580; zvuk kroz USB karticu ploče (ALC1220) i, ako imaš, slušalice.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | U Neo DOS-u `ZVUKIGRE` | *Zvuk igara: zvučnici, glasnoća 70 %.* |
| 2 | `ZVUKIGRE PROBA` sa zvučnicima | tri kratka pucnja: levo, ispred, pa desno; red se završava sa *Playing a stereo mix …* |
| 3 | `ZVUKIGRE SLUSALICE`, stavi slušalice, ponovo `ZVUKIGRE PROBA` | levi pucanj je jasno u levom uvu, desni u desnom, srednji u glavi; zapiši da li deluje šire nego na zvučnicima |
| 4 | Podešavanja › **Korisnik i profili**: dugmad *Zvuk igara* i klizač *Glasnoća igara* | dugmad pokazuju *Slušalice*; pomeri klizač na 40 i nazad; `ZVUKIGRE` u Neo DOS-u pokazuje isto |
| 5 | Traka menija › Programi › **Igre i odličja** › *Arena 22: Prvi dan*, Enter | naslov, pa runda 1; iza starog grada preko reke meka plava brda (Voxel Space); fotografija |
| 6 | Pucaj sa **Space**, pa **klikni** negde na pod | svaki pucanj zvuči; klik okreće robota ka tački ispod miša i puca |
| 7 | Pogodi kontejner sa leve strane, pa jedan sa desne | udarci i lom dolaze sa te strane; dron koji padne je meka eksplozija tamo gde je bio |
| 8 | Pusti da te dron dodirne | zujanje; robot treperi |
| 9 | Pritisni **M** tri puta | Dijanina rečenica dole: *Zvuk: slušalice (M)*, *Zvuk: isključen (M)*, *Zvuk: zvučnici (M)*; isključen je zaista tih |
| 10 | Završi rundu 1 | četiri note naviše kad se runda dobije; odličje dodaje dve svetle note |
| 11 | Izađi iz igre, pa `ARENA22 BENCH` | red sa slikama, pa *Zvuk: 10 miksova svih 8 zvukova za N ms*; zapiši oba broja ovde |
| 12 | `ZVUKIGRE ISKLJUCENO`, ponovo pokreni igru, pucaj | tišina; zatim `ZVUKIGRE ZVUCNICI` |

Isto kao spisak: 1) ZVUKIGRE; 2) PROBA na zvučnicima; 3) PROBA na slušalicama; 4) dugmad i klizač u Podešavanjima; 5) brda; 6) Space i klik koji nišani; 7) zvuci sleva i zdesna; 8) zujanje kad te pogode; 9) M tri puta; 10) note runde; 11) BENCH sa mikserom; 12) ISKLJUCENO je tiho.

## 4cz. Arena 22: Prvi dan i Neo odličja (24. decembar 2026, koraci 1378 i 1379)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 20 minuta (jedan ceo dan igre). Na WRX80 sa Arc B580 na 1920 x 1080.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | U Neo DOS-u `ODLICJA` (ili `TROPHY`) | deset odličja Prvog dana, sva sa tačkom i savetom, jedno kao znak pitanja (tajno); brojevi 0 bronza, 0 srebro, 0 zlato, 0 platina; prekidač Tiho |
| 2 | Traka menija › **Programi** › **Igre i odličja** › *Arena 22: Prvi dan* | prozor *Arena 22*: naslov, Beograd na vodi 2126, tri robota (Vrabac, Lala, Puž); fotografija |
| 3 | Sačekaj 6 sekundi bez tastera | demo igra sam (*DEMO* gore); bilo koji taster vraća naslov |
| 4 | Izaberi **3** (Puž), Enter | runda 1: šetalište pored Save, čamci, staklo, lampe, kiosci, kontejneri; robot i četiri drona; fotografija |
| 5 | Strelice (ili W A S D) i **Space**; pogodi kontejner nekoliko puta | robot se kreće i puca; kontejner dobije pukotine, pa padne u ruševinu sa krhotinama; staklo pada od jednog pogotka |
| 6 | Pritisni **H** jednom | Dijanin savet dole (ovaj dan neće dati *Dijana je ponosna*) |
| 7 | Pritisni **Esc**, pa **Enter** | Pauza, pa igra ide dalje |
| 8 | Završi rundu 1, izaberi **2**, pa u rundi 2 probaj **Ctrl+Space** (ili X) | nadogradnje: Oklop, Drugo oružje, Brzina; Dijanin savet se menja sa strelicama; drugo oružje je talas koji ruši sve oko robota |
| 9 | Završi dan (runda 3) | kartica sa pričom, pa *Odličja Prvog dana* sa ikonom, imenom i rečenicom svakog; Esc zatvara prozor |
| 10 | Nazad u Neo DOS-u, pa klikni na **karticu** gore desno | redovi *Odličje: …* za ono što si osvojio; jedna kartica sa ikonom (Tiho: samo jedna u ovom satu); na klik Dijana izgovori rečenicu odličja; fotografija |
| 11 | `ARENA22 BENCH` | oko 300 slika, slika u sekundi i vreme prve slike; upiši brojeve ovde |
| 12 | `ODLICJA EXPORT TO USB0:odlicja.txt` (stik u računaru), pa Podešavanja › **Korisnik i profili** › Odličja **Isključeno** i nazad **Tiho** | fajl na stiku (otvori ga na Windows-u: običan tekst); prekidač se menja; `ODLICJA` posle restarta Nea i dalje nabraja odličja |

Isto kao spisak: 1) ODLICJA pre; 2) igra iz menija Programi; 3) demo; 4) runda 1 sa Pužem; 5) kretanje, pucanje, kontejner pada; 6) savet; 7) pauza; 8) nadogradnja i drugo oružje; 9) kraj dana i odličja; 10) kartica i Dijana; 11) brojevi BENCH-a; 12) izvoz, prekidač u Podešavanjima, posle restarta.

## 4cu. Meniji po grupama, Više opcija i Podešavanja sa ikonicama (24. decembar 2026, koraci 1375 do 1377)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Traka menija › **Neo** | gore O sistemu, Neo DOS, Podešavanja…; pa sedam grupa sa „›” (Računar do Alati); dole Ponovo pokreni Neo, Odjavi se…, Laku noć, Više opcija…; fotografija |
| 2 | Neo › klik na **Diskovi** | podmeni se otvara u stranu (Diskovi i stikovi, Particije, …); klik na *Particije* pokreće `PART` u Neo DOS-u |
| 3 | Traka menija › **Prikaz**, pa **Programi**, pa **Pomoć** | Prikaz: Izgled, Izaberi izgled…, Jezik i šest grupa; Programi: Gramofon, Pisanje i brojevi, Slike i znanje, Uređaji; Pomoć: četiri naslova sa stavkama ispod, bez podmenija |
| 4 | Drži **desno dugme** na naslovu Neo, pređi preko *Mreža*, pa pusti na *Wi-Fi* | Amiga način: podmeni se otvori dok držiš, Wi-Fi se pokrene |
| 5 | Neo › **Podešavanja…** (ili Neo start meni › Podešavanja) | prozor sa devet ikonica: Izgled, Zvuk, Mreža, Jezik i tastatura, Ekran i napajanje, Uređaji, Korisnik i profili, Privatnost, Meniji; fotografija |
| 6 | Klik na **Izgled**, pa na *Efekti › Puno*, pa *Sat › Brojevi* | dugme postaje zeleno, efekti i sat se promene odmah; prozor ostaje napred |
| 7 | **< Sve**, pa **Jezik i tastatura**, pa *Tastatura* (padajuća lista) › Srpska ćirilica | lista se otvori ispod, izbor se primeni; `GETENV kbd` u Neo DOS-u kaže srcyr |
| 8 | Bilo koji meni › **Više opcija…** | Podešavanja › Meniji: Raspored, Stručne stavke, Imena komandi, Prečice, Podmeni se otvara, Omiljeno na vrhu (klizač), Grupe menija; desno kvačice za grupe |
| 9 | Uključi **Stručne stavke**, pa otvori Neo › Diskovi | na dnu podmenija *Spas tabele particija* |
| 10 | Klikni **Ravna lista**, pa otvori Neo | sve grupe sa naslovima u kolonama, bez podmenija; vrati na *Grupe* |
| 11 | Skini kvačicu sa **Alati**, otvori Neo | grupa Alati je nestala; vrati kvačicu |
| 12 | Tri puta Neo › Diskovi › Brzina diskova, pa otvori Neo | na vrhu naslov *Omiljeno* i *Brzina diskova* |
| 13 | U Neo DOS-u `MENU`, pa `MENU SET NAMES ON`, pa otvori Neo › Diskovi | spisak podešavanja i 21 grupa; posle toga *Particije (PART)* sa imenom komande |
| 14 | Restartuj Neo (Neo › Ponovo pokreni Neo) | podešavanja menija ostaju (čuva ih ENVARC:); brojač omiljenih kreće od nule |

Isto kao lista: 1) meni Neo po grupama; 2) podmeni Diskovi; 3) Prikaz, Programi, Pomoć; 4) desno dugme po Amiga načinu; 5) Podešavanja sa ikonicama; 6) Efekti i Sat iz prozora; 7) padajuća lista Tastatura; 8) Više opcija…; 9) stručne stavke; 10) ravna lista; 11) sakrivena grupa; 12) Omiljeno na vrhu; 13) MENU i imena komandi; 14) posle restarta.

## 4ct. Objekti iz Neo BASIC-a, Tab, Alt+Tab (24. decembar 2026, runda 25)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 5 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Na stolu otvori dva prozora (Neo DOS i Podešavanja), pa nekoliko puta **Alt+Tab** | svaki pritisak donosi sledeći prozor napred, kao Win+Tab |
| 2 | Drži Alt i pritisni Shift, pusti | raspored tastature se i dalje menja (Alt+Shift), Alt+Tab ga nije pokvario |
| 3 | `UI CLEAR`, `UI NEW group`, `UI NEW slider IN 0`, `UI NEW button IN 0 Sada`, pa `UI TASTER TAB`, `UI TASTER DESNO`, `UI SHOW 12` | *Fokus: #1 slider value=1*; klizač je nacrtan sa uglastim zagradama `< >` |
| 4 | `BASIC g=NEWOBJECT("group"):s=NEWOBJECT("slider",g):SETATTR s,"value",40:DOS "UI SHOW 10"` | okvir sa klizačem popunjenim oko 40 % |

Isto kao spisak: 1) Alt+Tab; 2) Alt+Shift i dalje menja raspored; 3) Tab i strelice u UI; 4) objekti iz Neo BASIC-a.

## 4cs. Neo BOOPSI i OTVORIBIBLIOTEKU (24. decembar 2026, runda 24)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 5 minuta. Ovo je alat za one koji pišu programe; prozor na stolu dolazi kasnije.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `KLASE` (EN `CLASSES`), pa `KLASE slider` | 12 klasa sa Amiga imenima; atributi klizača sa vrstom |
| 2 | Red vožnje iz docs/NEO-BOOPSI.md, odeljak 6, red po red | posle `UI SHOW` okvir sa *Sat*, trakom i *14* ispod; `UI SET 3 value 99` zadrži 23 (fotografija) |
| 3 | `UI TEXT 2 Час поласка`, pa `UI SHOW` | prozor je sam širi, ćirilični natpis staje |
| 4 | `OTVORIBIBLIOTEKU intuition.library 0.1`, pa `LIBSTAT` | *neo-ui.library 0.1.0 otvorena (i kao: intuition.library)*; LIBSTAT pokazuje *Otvorena: neo-ui.library 0.1.0* |
| 5 | `OTVORIBIBLIOTEKU neo-zip 2.0` | *je starija od tražene 2.0* |

Isto kao spisak: 1) KLASE; 2) red vožnje; 3) ćirilični natpis; 4) OTVORIBIBLIOTEKU i LIBSTAT; 5) prenova verzija.

## 4cr. Saveti za programe sa Windowsa, dvojezična prva strana, tamno Svetlo okno (24. decembar 2026, runda 23)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 5 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `PRELAZAK WINDOWS PROBA` | posle plana: *Programi sa ovog Windowsa i Neo program za svaki*, po jedan red za svaki program koji Neo zna u Program Files (Office, Firefox, VLC, 7-Zip, GIMP...) sa naredbom za probu (fotografija) |
| 2 | `POCETAK` (EN `STARTER`) | prvi redovi su odjednom na srpskoj latinici, srpskoj ćirilici i engleskom; pitanje 1 nudi sr, cyr, en ili oba |
| 3 | `SETENV SAVE look bright`, pa `SVETLO TAMNO UKLJ` (EN `BRIGHT DARK ON`) | isti izgled sa tamnim panelima i svetloplavim akcentom (fotografija); `SVETLO TAMNO ISKLJ` vraća svetle panele |

Isto kao spisak: 1) saveti za programe u PRELAZAK; 2) POCETAK na tri pisma; 3) SVETLO TAMNO uklj i isklj.

## 4cq. Tastature sa Windowsa, manja slika za start (24. decembar 2026, runda 22)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 5 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `TASTATURA SA WINDOWSA PROBA` (EN `KEYMAP FROM WINDOWS PRETEND`) | tastature koje je tvoj Windows imao (na primer *srpska latinica*, *srpska ćirilica*, *engleska (SAD)*) i Neo raspored za svaku; ništa se ne menja (fotografija) |
| 2 | `TASTATURA SA WINDOWSA` | isti spisak, pa *Tastatura: SR* (ili prva nađena); sa dve ili više: *Alt+Shift menja raspored kao na Windowsu* |
| 3 | Pritisni Alt+Shift i otkucaj nekoliko slova | raspored na Traci se promeni i slova ga prate |
| 4 | Pokreni Neo sa stika i zapamti koliko traje do stola | otprilike brzo kao ranije (dva velika programa su sada spakovana na stiku i raspakuju se pri startu); `SYSCHECK` kaže da je sistem čitav |

Isto kao spisak: 1) TASTATURA SA WINDOWSA PROBA; 2) TASTATURA SA WINDOWSA; 3) Alt+Shift; 4) vreme starta i SYSCHECK.

## 4cp. Prelazak sa Windowsa, dva nova vodiča, izgled Svetlo okno (24. decembar 2026, runda 21)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Windows particiju zaključanu BitLocker-om Neo ne može da pročita; tada uzmi USB stik sa kopijom svoje fascikle `Users\<ime>`. Oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `PRELAZAK WINDOWS PROBA` (EN `COMEOVER WINDOWS PRETEND`) | Windows disk (DH1: ili USB0:) i tvoja fascikla pod `Users/`; koliko fajlova ima u Dokumentima, Slikama, Muzici, Videu i na Radnoj površini; *Obeleživači iz Chrome-a* ili *Edge-a* ako ih imaš; ništa se ne kopira (fotografija) |
| 2 | Ako pokaže više ljudi: `PRELAZAK WINDOWS PROBA KORISNIK <ime>` | plan za tu fasciklu |
| 3 | `PRELAZAK WINDOWS` (dodaj `KORISNIK <ime>` ako treba) | brojevi po fasciklama, *Obeleživači uvezeni*, *Gotovo: ... Izveštaj: DH0:work/windows/comeover.txt*; sa mnogo fajlova potraje (fotografija) |
| 4 | `DIR DH0:work/windows/Documents/` i `TYPE` stari .txt na srpskom | fajlovi su tu; stari tekstovi sa č, ć, š, ž se vide kako treba (pretvoreni su u UTF-8) |
| 5 | Posle toga pokreni Windows | sve je i dalje tamo: Neo je samo kopirao |
| 6 | `PRELAZAK WINDOWS` još jednom | *0 kopirano, N već tu*: drugi put donosi samo novo |
| 7 | `VODIC`, pa `VODIC PRELAZAK` i `VODIC NASLOV` | spisak ima *Prelazak sa Windowsa* i *Naslov za film*; svaki vodič pita, pokaže plan, pa uradi |
| 8 | Neo meni › Izgled › *Svetlo okno*, ili `SETENV SAVE look bright` | svetao, miran sto sa plavim akcentom i zaobljenim uglovima; Win+L ide dalje na Neo Srebro (fotografija) |

Isto kao spisak: 1) PRELAZAK WINDOWS PROBA; 2) KORISNIK <ime>; 3) PRELAZAK WINDOWS; 4) DIR i TYPE u DH0:work/windows/; 5) Windows netaknut; 6) drugi put; 7) vodiči prelazak i naslov; 8) izgled Svetlo okno.

## 4co. Mali mesec sa sata, tajmer i štoperica, Windows raspored i Alt+F4 (24. decembar 2026, runda 20)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Klikni vreme na Traci | Dijana kaže datum, a Neo DOS pokaže ovaj mesec sa brojevima nedelja, danas označen sa `<` |
| 2 | `CAL SLAVA 19.12 Sveti Nikola`, pa `CAL 2026-12` i `CAL 2027` | `19S` u decembru; cela 2027. po tri meseca u redu, praznici označeni sa `*` (fotografija) |
| 3 | `TAJMER 1`, pa zatvori ili spusti Neo DOS i sačekaj minut | obaveštenje *TIMER 1 min* i Dijana kaže *Vreme je isteklo!* |
| 4 | `STOPERICA`, sačekaj, `STOPERICA KRUG`, `STOPERICA STANI` | krug i ukupno u minutima, sekundama i desetinkama |
| 5 | `RASPORED WINDOWS` | traka menija gore odmah nestane; Neo dugme na Traci otvara Neo meni |
| 6 | Otvori Kalkulator ili prozor dobrodošlice i pritisni Alt+F4 | prozor se zatvori; Neo DOS ode na Traku i Dijana kaže zašto |
| 7 | `RASPORED KLASICNI` | traka menija se vrati |

Isto kao spisak: 1) klik na sat; 2) CAL sa slavom i godinom; 3) TAJMER; 4) STOPERICA; 5) RASPORED WINDOWS; 6) Alt+F4; 7) RASPORED KLASICNI.

## 4cn. Jedan prekidač za jednostavan Neo, srpski naslovi za video, proba drajvera, SATA ponovo (24. decembar 2026, runda 19)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `JEDNOSTAVNO ON`, pa `HELP` | *Jednostavno: uključeno*; HELP pokazuje dvanaest naredbi za početak; `JEDNOSTAVNO OFF` vraća Stručno i efekte |
| 2 | `JEDNOSTAVNO QUILL ON`, pa `JEDNOSTAVNO QUILL` | *Jednostavno za quill: uključeno* |
| 3 | `VIDEO NASLOVI`, pa `VIDEO NASLOV slava Srećna slava!` | pet vrsta naslova; *Naslov: DH0:Videos/titles/slava-srecna-slava.ass*; pogledaj ga sa `TYPE` |
| 4 | Kopiraj taj `.ass` fajl na stik i otvori neki video sa njim u VLC-u ili mpv-u na Windows-u | naslov u sredini pet sekundi, polako se pojavi i nestane (fotografija) |
| 5 | `DRIVERS MAP`, pa `DRIVERS TRY <broj tvog SATA-a> NATIVE`, pa `DRIVERS BACK <broj>` | *izabrano: native*, odmah se pokrene MOUNT kao proba; *nazad na native* |
| 6 | `MOUNT` na WRX80 sa SATA diskom | svaki SATA disk kaže *NCQ, 32 deep* (ili *no NCQ*) (fotografija) |
| 7 | `MOUNT PONOVO` | *SATA ports looked at again: 0 new disk(s), 0 pulled out* |

Isto kao spisak: 1) JEDNOSTAVNO ON i HELP; 2) JEDNOSTAVNO za jedan program; 3) VIDEO NASLOV; 4) naslov u plejeru; 5) DRIVERS TRY i BACK; 6) NCQ u MOUNT-u; 7) MOUNT PONOVO.

## 4cm. Pisanje bez čuvanja, zupčanik, prvi red, FX TEST (24. decembar 2026, runda 18)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `PERO PISI Šoping lista`, `PERO PISI - hleb` | *Kept in DH0:Documents/soping-lista.md*, bez pitanja za čuvanje |
| 2 | `PERO NASLOV Badnje veče`, pa `PERO POSLEDNJI` | fajl dobija novo ime; poslednji redovi i mesto gde si stao |
| 3 | Klikni mali zupčanik dole desno na prozoru Neo DOS-a | Neo DOS pokaže *Settings for Neo DOS* |
| 4 | `ZAKACI desk keyboard`, pa `LUX desk` | *keyboard* pod *Napred*, ostalo pod *Još*; `OTKACI desk ALL` vraća prve tri |
| 5 | `FX TEST` na WRX80 | red i obaveštenje: ms po slici za Isključeno, Mirno i Puno (fotografija) |

Isto kao spisak: 1) PERO PISI; 2) PERO NASLOV i POSLEDNJI; 3) zupčanik; 4) ZAKACI i OTKACI; 5) FX TEST.

## 4cl. Testerski sto sa celom Word listom, snimak ekrana iz menija i u uglu, meniji koji staju (24. decembar 2026, runda 17)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 20 minuta. FAT32 ili exFAT stik.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `TESTER` | *Test zadaci ovog ISO-a:* broj zadataka iz Word fajla |
| 2 | `TESTER TASKS`, pa `TESTER TASKS 21` | 20 zadataka sa istim brojevima kao u Wordu, svaki sa listom i redom u zagradi, *[S-174 4cd/1]*; *Dalje: TESTER TASKS 21* |
| 3 | `TESTER KRENI 5`, označi tri zadatka, pa K | prvo zadatak 5; na kraju *Upisano USB0:tester-results.txt* |
| 4 | Otvori `tester-results.txt` sa stika na Windows-u | jedan red po zadatku sa tvojom oznakom i komentarom, zbir na kraju |
| 5 | **Prikaz › Snimak ekrana › Slikaj sada** sa utaknutim stikom | Dijana kaže da je slika na stiku; meni nije na slici |
| 6 | Pogledaj ugao posle 5 | mala slika ekrana sa *Na stik* i *Pošalji…*, šest sekundi |
| 7 | Win+Shift+P, pa *Pošalji…* u uglu | Neo DOS pokaže mesta za SENDTO za tu sliku |
| 8 | **Prikaz › Snimak ekrana › Snimaj video / stani** dvaput | snimanje počne, pa stane; kadrovi na stiku |
| 9 | Otvori **Prikaz** sa dugmetom jezika na S·E | nijedna stavka ne ulazi u susednu kolonu; znaci › i … se vide |
| 10 | `CUVAR GLANCE`, pa `CUVAR TEST` | taman ekran, vreme i datum u tamnosivoj; pomeranje vraća sto |
| 11 | `FIOKE` (ili `PROGDATA`) | fioke programa u PROGDATA: (možda još nijedna) |
| 12 | `SOUND` na WRX80 (kao 4ck red 21) | veb kamera je *a microphone only*; fotografija `BOOTLOG sound` |

Isto kao spisak: 1) TESTER broji Word listu; 2) TESTER TASKS po 20; 3) TESTER KRENI od 5; 4) TXT na Windows-u; 5) slika iz menija; 6) slika u uglu; 7) Pošalji… iz ugla; 8) snimak iz menija; 9) meni Prikaz staje; 10) CUVAR GLANCE; 11) FIOKE; 12) USB zvuk.

## 4ck. Čuvari za testere i čuvari za svaki dan: Bedem, Čuvar, NADJI, fascikla koja svira, Preuzimanja, Tišina i Privatnost u Brzom panelu (24. decembar 2026, runda 16)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 25 minuta. Stik sa dva ili tri WAV fajla i jednim PDF-om.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Meni za start › *debug (Bedem walls in the kernel heap)*, pa `BEDEM` | zidovi uključeni; red samotesta *Bedem ok*; jedan prepisan zid (od samog testa) |
| 2 | Običan start, `BEDEM` | *nije uključen u ovom startu*, i kako se uključuje |
| 3 | `CUVAR ON FULL DATESTAMP`, `PREKRSILAC` | ispod Kosača: *Enforcer hit:* sa datumom, razlogom i adresom |
| 4 | `NADJI` | *Program: crash*, *code +0x..*, adresa kao *memorija kernela* |
| 5 | `POGOCI`, restart, `TYPE DH0:system/hits.log` | pogodak je i posle restarta na disku |
| 6 | `TESTER REPORT` | izveštaj ima *Zero hits rule* i *Heap walls (Bedem)* |
| 7 | Kopiraj WAV-ove u `DH0:book/`, `PUSTI DH0:book/`, restart dok svira drugi, opet `PUSTI DH0:book/` | fajlovi jedan za drugim; drugi put *Nastavljam od 2* |
| 8 | `AUTOSAVE`, `AUTOSAVE EVERY 120` | spisak programa; *snimak na svaka 2 minuta* |
| 9 | `TOUR KARTICE` | pet kartica |
| 10 | `LOCALECHECK`, `LOCALECHECK en` | *Ništa ne nedostaje* |
| 11 | Kopiraj PDF i WAV u `DH0:Downloads/`, `PREUZIMANJA`, `PREUZIMANJA DO` | gde koji ide; pa traka do 100 % i *2 fajlova premešteno* |
| 12 | `NADJI SVE novo:1 u:DH0:` | samo današnji fajlovi |
| 13 | `ECHO # Naslov > DH0:a.md`, `CONVERT DH0:a.md TO HTML`, otvori a.html u Windows-u | veb strana sa naslovom |
| 14 | Win+A › *Tišina*, pa opet *Tišina* | bez zvukova i kretanja; pa nazad |
| 15 | Win+A › *Privatnost*, pa `GRAB`, pa opet *Privatnost* | slika ekrana odbijena, pa dozvoljena |
| 16 | Traka menija › Neo › *Popravi računar* | POPRAVI radi u Neo DOS-u |
| 17 | `STRUCNO ON quill`, `STRUCNO` | *Stručno za quill: uključeno*; prekidač profila kakav je bio |
| 18 | `LOOK FOTO` sa bledom fotografijom (sneg, nebo) | *Naglasak potamnjen da se čita* |
| 19 | Neka poslednja kopija bude starija od nedelju dana, restart | jedan red *Poslednja rezervna kopija je od pre N dana* |
| 20 | `MEMGUARD 50` na zauzetom računaru | mirna kartica u Neo DOS-u i obaveštenje na Traci |
| 21 | `SOUND`, `SOUND TEST`, `BOOTLOG sound` na WRX80 | veb kamera kao *a microphone only*; USB karta ploče nađena, ili red koji kaže zašto (fotografija) |

Isto kao spisak: 1) BEDEM sa stavkom debug; 2) BEDEM na običnom startu; 3) CUVAR FULL sa PREKRSILAC; 4) NADJI; 5) pogoci na disku posle restarta; 6) pravila pogodaka u izveštaju; 7) PUSTI fasciklu i nastavi; 8) AUTOSAVE; 9) TOUR KARTICE; 10) LOCALECHECK; 11) PREUZIMANJA; 12) NADJI SVE novo:; 13) CONVERT TO HTML; 14) Tišina u Brzom panelu; 15) Privatnost u Brzom panelu; 16) Neo › Popravi računar; 17) STRUCNO po programu; 18) kontrast u LOOK FOTO; 19) podsetnik za kopiju; 20) MEMGUARD na Traci; 21) USB zvuk na WRX80.

## 4cj. Mirno i jednostavno: kratka pomoć, Stručno, Popravi računar, čuvar memorije, pogoci, privatnost, tri izgleda, izgled iz slike, paketi (24. decembar 2026, runda 15)

Za ISO na 5 %. **Zapiši BitLocker ključ pre testa.** Oko 25 minuta. Priključi FAT32 ili exFAT stik sa jednom JPEG fotografijom.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `HELP KRATKO`, pa `HELP SVE` | dvanaest naredbi za početak; pa ceo spisak |
| 2 | `STRUCNO ON`, `PREFS`, `STRUCNO OFF`, `PREFS` | prvo napredni redovi, pa svakodnevni |
| 3 | `POPRAVI` | provera sistema i diska; imenovani poslednji zaustavljeni program i tačka povratka |
| 4 | `MEMGUARD` | slobodna memorija u %, i kad čuvar progovara (10 %) |
| 5 | `PREKRSILAC`, pa `POGOCI` | poznati pogodak zaustavljen, Neo DOS radi dalje; POGOCI pokazuje jedan red |
| 6 | `TESTER REPORT` | izveštaj na stiku ima red *Hits this session* |
| 7 | `PRIVATNOST ON`, `GRAB`, `KAMERA`, `PRIVATNOST OFF`, `GRAB` | GRAB i KAMERA odbijeni dok je uključeno; posle OFF slikanje ekrana opet radi |
| 8 | `LOOK BIRAJ`, pa `LOOK BIRAJ 2`, pa `LOOK BIRAJ 1` | tri izgleda; Klasičan (Workbench), pa opet Neo Silver |
| 9 | `LOOK FOTO USB0:<slika>.jpg` | deset boja iz fotografije, izgled se menja prema njoj |
| 10 | `BACKUP STANJE`, `BACKUP DH0:`, `BACKUP STANJE` | *još nijedna*, pa najnovija kopija sa datumom |
| 11 | `TASTERI` | četrnaest tastera radnog stola i Neo DOS-a; `KEYS FROM amiga` i dalje stara tabela |
| 12 | `CONVERT notes.txt`, `CONVERT list.csv` | u šta svaki fajl može da se pretvori |
| 13 | `NADJI SVE vrsta:slika u:USB0:`, `NADJI SVE velicina>1mb` | samo fotografije sa stika; samo veliki fajlovi |
| 14 | `MAKEDIR DH0:app`, `ECHO hi > DH0:app/a.txt`, `SVUDA PACK DH0:app DH0:app.neoapp` | tekstualna traka do 100 %, pa *Napravljen paket* |
| 15 | `LOOK UNUTRA DH0:app.neoapp` | manifest i a.txt, označeni *izvor, čitljiv* |
| 16 | `RENAME DH0:app/a.txt DH0:app/b.txt` | ispod: *UNDO ili Win+U vraća staro ime* |
| 17 | `TYPE nema.txt` | greška, pa *Šta sad? STASAD kaže sledeći korak* |
| 18 | `STARTER` do kraja | *Prvi start je trajao N s (cilj je ispod dva minuta)* |
| 19 | `HELP KRATKO` na srpskom (`LANG sr`) | *Za početak*, naredbe sa *<fajl>* |
| 20 | Izbroj klikove za 20 poslova iz docs/CLICKS.sr.md na radnom stolu | upiši broj u kolonu *Sto danas*; preko tri je greška |

Isto kao spisak: 1) HELP KRATKO i SVE; 2) STRUCNO i PREFS; 3) POPRAVI; 4) MEMGUARD; 5) PREKRSILAC i POGOCI; 6) pogoci u TESTER REPORT; 7) PRIVATNOST ON/OFF; 8) LOOK BIRAJ; 9) LOOK FOTO; 10) BACKUP STANJE; 11) TASTERI; 12) CONVERT ciljevi; 13) NADJI SVE filteri; 14) SVUDA PACK; 15) LOOK UNUTRA; 16) napomena o poništavanju posle RENAME; 17) sledeći korak posle greške; 18) vreme STARTER-a; 19) kratka pomoć na srpskom; 20) klikovi za 20 poslova.

## 4ci. Svaki dan lakše: jedan klizač, jedan prekidač za tišinu, probanje izgleda, skorašnji rad, Pošalji u, brze radnje, slike, titlovi, osobine, Otvori (24. decembar 2026, runda 14)

Uz ISO na 4 %. **Zapiši BitLocker ključ pre testa.** Oko 25 minuta. Priključi FAT32 ili exFAT stik; za red 9 telefon ili karticu sa fasciklom DCIM.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `LAKSE 4`, pa `LAKSE 1` | krupniji tekst, veća površina i visok kontrast; pa opet obično |
| 2 | `TISINA ON`, `NOTIFY Test`, pa `TISINA OFF` | bez zvukova, bez kretanja, obaveštenje čeka; OFF vraća sve i pokazuje šta je čekalo |
| 3 | `LOOK TRY starke`, pa `LOOK BACK` | izgled Starke na trenutak, pa opet stari |
| 4 | `LOOK TRY glass`, `LOOK KEEP`, restart | Staklo ostaje i posle restarta |
| 5 | `TYPE S:startup-sequence`, pa `NASTAVI`, pa `NASTAVI 1` | fajl je na spisku skorašnjeg rada, NASTAVI 1 ga opet pokazuje; spisak ostaje i posle restarta |
| 6 | `POSALJIU S:startup-sequence`, pa `POSALJIU S:startup-sequence USB` | mesta gde može; pa kopija na stiku |
| 7 | `RADNJE DH0:*.txt`, pa `RADNJE DH0:*.txt 1` | radnje za tekstualne fajlove; 1 svaki pretvara u ćirilicu |
| 8 | `OSOBINE DH0:notes.txt author=Vojin rating=5`, `UPIT author=voj` | fajl je nađen po osobini |
| 9 | `SLIKE UVEZI` sa telefonom ili karticom, pa isto još jednom | nove slike u DH0:Photos/<godina-mesec>/, drugi put sve *već uvezenih* |
| 10 | `TITLOVI USB0:film.mkv` sa `film.sr.srt` pored | fajl titlova, označen kao srpski; `TITLOVI USB0:film.sr.srt` pokazuje prve redove |
| 11 | `OTVORI DH0:list.csv`, `OTVORISA .csv sheet`, `OTVORI DH0:list.csv`, `OTVORISA .csv DEFAULT` | prvo kao tabela, pa u Tablici, pa opet tabela |
| 12 | otkucaj nekoliko naredbi, restart, Ctrl+R posle `dir` | istorija je preživela restart; Ctrl+R vraća poslednji red sa *dir* |
| 13 | `DRIVERS MAP` | svaki uređaj: Neo (svoj), Linux domen ili još niko, sa zbirom |
| 14 | `BRZINA ISTORIJA` posle dva-tri starta | startovi sa vremenima; spor start je imenovan |
| 15 | kopiraj podebljanu reč sa veb strane ili iz Pera, pa `ISECCI OBICNO` | isečak je običan tekst (bez zvezdica, oznaka i zakrivljenih navodnika) |
| 16 | `RECIPE SAVE`, promeni izgled, `RECIPE SHOW` | red izgleda je označen * sa sadašnjom vrednošću; ostali *isto* |
| 17 | `NADJI SVE bech` | ništa, pa *Možda si mislio: bench* |
| 18 | `DIR DH0:` uz `TZ Europe/Belgrade` | vremena fajlova su lokalna, kao na satu Trake |
| 19 | klik na brojčanik Metra (ne na naslov) | otvara se Domar, Dijana kaže koliko je procesor zauzet |
| 20 | `STARTER` do kraja | tri pitanja, pa *Izabrano za tebe*: efekti, tastatura, rezervna kopija, veličina teksta |

Isto kao lista: 1) LAKSE 4 i 1; 2) TISINA ON/OFF; 3) LOOK TRY i BACK; 4) LOOK KEEP preko restarta; 5) NASTAVI; 6) POSALJIU; 7) RADNJE; 8) OSOBINE i UPIT; 9) SLIKE UVEZI dvaput; 10) TITLOVI; 11) OTVORI i OTVORISA; 12) istorija preko restarta i Ctrl+R; 13) DRIVERS MAP; 14) BRZINA ISTORIJA; 15) ISECCI OBICNO; 16) RECIPE SHOW oznake; 17) NADJI SVE sa greškom u kucanju; 18) DIR u lokalnom vremenu; 19) klik na Metar; 20) podrazumevano iz STARTER-a.

## 4ch. Fokus i Igra, zvučni profili, zaključan folder, obeleživači, podaci o videu, treker, jedna pretraga (24. decembar 2026, runda 13)

Uz ISO na 4 %. **Zapiši BitLocker ključ pre testa.** Oko 25 minuta. Ubaci FAT32 ili exFAT stik. Stari redovi o Traka menija › Pomoć › *Neo Kit* (4ak red 11, 4am red 4) više ne važe: taj izlog je prešao u SDK.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `FOKUS RAD`, pa dvaput `NOTIFY Test`, pa `FOKUS ISKLJUCI` | prvo obaveštenje čeka, drugo zvoni (ista poruka za 15 minuta); FOKUS ISKLJUCI pokaže šta je čekalo |
| 2 | `FOKUS DOZVOLI Mama`, `FOKUS UCENJE`, `NOTIFY Mama zove`, `FOKUS ISKLJUCI` | poruka sa *Mama* prođe odmah |
| 3 | `IGRA ON`, pogledaj prozore, pa `IGRA OFF` | efekti isključeni (bez senki i pokreta), pa vraćeni kako su bili |
| 4 | `ZVUKPROFIL TIHO DO <vreme za 2 minuta>`, otkucaj `xyzzy`, sačekaj, otkucaj `ver` | nema zvuka greške; posle tog vremena *vreme je isteklo, opet Obično* |
| 5 | `UMESTO word`, `UMESTO photoshop`, `UMESTO` | Neo program za svaki; ceo spisak od 22 |
| 6 | `RIZNICA DOSEG games`, pa `RIZNICA DOSEG` | fajlovi, mreža, kamera i mikrofon običnim rečima, uz boju poverenja |
| 7 | `CPU FIT` | *x86-64-v3* i *glavno Neo izdanje* na Threadripper-u |
| 8 | Firefox, Chrome ili Edge: izvezi obeleživače u HTML na stik; `OBELEZIVACI UVEZI USB0:<fajl>.html`, pa `OBELEZIVACI` i `OBELEZIVACI NADJI <reč>` | obeleživači sa adresama; drugi uvoz ne dodaje ništa |
| 9 | `MOUNT` Windows particiju, `OBELEZIVACI GDE`, pa `OBELEZIVACI UVEZI <disk>:Users/<ti>/AppData/Local/Google/Chrome/User Data/Default/Bookmarks` | Chrome obeleživači pravo sa Windows-a |
| 10 | `WRITE DH0:privatno/a.txt tajna`, `TREZOR ZAKLJUCAJ DH0:privatno/ <lozinka od 8+>`, `DIR DH0:privatno/`, `TREZOR OTVORI DH0:privatno/ <lozinka>`, `TYPE DH0:privatno/a.txt` | samo *a.txt.locked*, prikazan ključ za oporavak; posle OTVORI tekst je opet tu |
| 11 | Zaključaj opet, pa `TREZOR OTVORI DH0:privatno/ <ključ za oporavak>` | otvara se i ključem za oporavak |
| 12 | `TREKER PUSTI` | kratka melodija: vodeći glas, bas i bubnjevi |
| 13 | Kopiraj MP4 ili MKV sa Windows-a na stik, `VIDEO INFO USB0:<fajl>` | trajanje, veličina slike i kodeci (na primer avc1, mp4a ili V_VP9) |
| 14 | `VIDEO MOTOR`, `VIDEO IZVOZ` | Intel Arc: *oneVPL / VA-API*; tri izvoza |
| 15 | `WRITE DH0:t.txt Zdravo, ljubav i džem`, `PRETVORI DH0:t.txt U CIR`, `TYPE DH0:t.cir.txt` | *Здраво, љубав и џем*; obaveštenje *Pretvoreno* |
| 16 | Stavi Kickstart ROM (iz Amiga Forever ili sa tvoje Amige) na stik, `AMIGA ROMS` | fajl, veličina i verzija Kickstart-a |
| 17 | `PUTANJA DH0:s/startup` | *DH0: › s › startup* i šta je pored svakog dela |
| 18 | `JEDANPOSAO ON`, `WIZARD language`, Q za kraj, `JEDANPOSAO OFF` | ime vodiča krupno u okviru |
| 19 | Na radnom stolu desni klik u gornjem pojasu ekrana gde nema prozora | spusti se meni iznad pokazivača (prvi, ako iznad nema naslova) |
| 20 | `NADJI SVE bench` | naredba, tema pomoći i podešavanja sa tom reči |
| 21 | `INSTALL UPDATE` sa novog stika (kao ranije), restart, pogledaj prve redove, pa `TACKAPOVRATKA` | *Tačka povratka: N podešavanja sačuvano* pre osvežavanja; posle restarta jednom *Neo je osvežen…*; TACKAPOVRATKA pokaže datum. **O sistemu** mora da pokaže novi build |

Isto kao lista: 1) FOKUS RAD, dvaput NOTIFY, FOKUS ISKLJUCI; 2) FOKUS DOZVOLI; 3) IGRA ON/OFF; 4) ZVUKPROFIL TIHO DO; 5) UMESTO; 6) RIZNICA DOSEG; 7) CPU FIT; 8) OBELEZIVACI UVEZI html; 9) OBELEZIVACI iz Chrome-a na Windows-u; 10) TREZOR ZAKLJUCAJ/OTVORI; 11) TREZOR ključ za oporavak; 12) TREKER PUSTI; 13) VIDEO INFO; 14) VIDEO MOTOR/IZVOZ; 15) PRETVORI U CIR; 16) AMIGA ROMS; 17) PUTANJA; 18) JEDANPOSAO; 19) desni klik gore; 20) NADJI SVE; 21) INSTALL UPDATE i TACKAPOVRATKA.

## 4cg. Neo BASIC na srpskom, Tab, skripte koje vode programe, makroi, Plumber, omiljeni, piktogrami, tabele, odlazna pošta (24. decembar 2026, runda 12)

Uz ISO posle S-173. **Zapiši BitLocker ključ pre testa.** Oko 25 minuta. Uključi FAT32 ili exFAT stik.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `BASIC 10 ZA I = 1 DO 3: STAMPAJ I: SLEDECI I` | 1, 2 i 3 u tri reda: program sa srpskim rečima radi |
| 2 | `WRITE DH0:p.bas 10 ZA I = 1 DO 2: STAMPAJ I: SLEDECI I`, pa `BASIC SHOW DH0:p.bas EN` i `BASIC SHOW DH0:p.bas CIR` | isti program sa FOR, PRINT, NEXT, pa sa ЗА, ШТАМПАЈ, СЛЕДЕЋИ; `JEZIK KEYWORDS CIR` čini ćirilicu podrazumevanom |
| 3 | Otkucaj `plu` i pritisni Tab; otkucaj `sa` i pritisni Tab dva puta | prvo postane `plumb `; drugo izlista SAVER, SAMPLES i ostale naredbe koje tako počinju |
| 4 | `ADRESA PERO NEW DH0:a.md` | Pero napravi fajl, kao `QUILL NEW DH0:a.md` |
| 5 | Stavi `ADDRESS QUILL` u skriptu (`ECHO ADDRESS QUILL > DH0:s1`) i pokreni `EXECUTE DH0:s1` | *Brava: skripta hoće da upravlja portom QUILL*; posle `ADDRESS ALLOW QUILL` skripta sme |
| 6 | `MAKRO RECORD m1`, `VER`, `DATE`, `MAKRO STOP`, pa `MAKRO PLAY m1` | VER i DATE se izvrše sami |
| 7 | `MAKRO BASIC m1`, pa `TYPE DH0:macros/m1.bas` i `BASIC DH0:macros/m1.bas` | Neo BASIC program sa redovima `DOS "ver"` koji radi isto |
| 8 | `TTP dir`, otkucaj `DH0:`, Enter; pa opet `TTP dir` i samo Enter | izvrši se DIR DH0:; drugi put ponude se i upotrebe prošli parametri |
| 9 | `POSALJI https://neo.rs`, `POSALJI "Knez Mihailova ulica 12"`, `POSALJI DH0:t.csv` | strana Putnika, adresa sa linkom za mapu, tabela |
| 10 | `PLUMB ADD .txt type {}`, `PLUMB RULES` | tvoje pravilo je prvo na spisku |
| 11 | `OMILJENI ADD Gramofon`, `OMILJENI ADD Sat`, `OMILJENI`, `OMILJENI RUN 1` | dve velike pločice; RUN 1 pokreće prvu (najviše 8) |
| 12 | `PIKTOGRAM kafa`, `PIKTOGRAM kuća`, `PICTO LIST` | šolja kafe i kuća od velikih tačaka; 24 imena na srpskom i engleskom |
| 13 | `POCETAK` | tri pitanja (jezik, izgled, moto dana); svaki odgovor se pamti |
| 14 | Kopiraj .csv iz Windows-a (Excel: Sačuvaj kao CSV) na stik, pa `TABLICA USB0:<fajl>.csv`, pa sa `WHERE <kolona>=<vrednost> SORT <kolona>` | poravnata tabela; samo traženi redovi, sortirani (brojevi kao brojevi) |
| 15 | `QUILL LETTER DH0:l.md`, `QUILL MAIL DH0:l.md TO ti@primer.rs`, pa `ODLAZNA ADD DH0:l.eml 2`, `ODLAZNA`, `ODLAZNA UNDO 1` | pismo čeka dva minuta i može da se vrati |
| 16 | `SETENV SAVE myname Vojin`, `SETENV SAVE myplace Beograd`, pa `SABLON USE hvala DH0:h.txt TO Jovane` i `TYPE DH0:h.txt` | *Beograd, <danas>*, *Poštovani Jovane*, i tvoje ime na kraju |
| 17 | `ZBORNO SET Izlet "Trg Republike 1, Beograd"`, `ZBORNO` | zborno mesto sa linkom za OpenStreetMap |
| 18 | `ASSIGN W: DH0:`, `ASSIGN W: USB0: ADD`, `ASSIGN LAYERS W: README` | dva sloja; README dolazi sa DH0: |
| 19 | Otkucaj `foo`, pa `STASAD` | šta dalje: HELP, Tab ili program iz BIN: |
| 20 | `PERO MAP DH0:l.md "Kalemegdan, Beograd"`, `TYPE DH0:l.md` | link za mapu na kraju pisma |
| 21 | `DISC IMAGE DH0:iso/ TO DH0:x.iso` (posle `ECHO hello > DH0:iso/a.txt`), pa `DIR DH0:x.iso/` i `TYPE DH0:x.iso/a.txt` | slika se sama montira kao CD0:; *hello* |

Isto kao spisak: 1) BASIC 10 ZA I = 1 DO 3: STAMPAJ I: SLEDECI I; 2) WRITE DH0:p.bas 10 ZA I = 1 DO 2: STAMPAJ I: SLEDECI I; 3) plu; 4) ADRESA PERO NEW DH0:a.md; 5) ADDRESS QUILL; 6) MAKRO RECORD m1; 7) MAKRO BASIC m1; 8) TTP dir; 9) POSALJI https://neo.rs; 10) PLUMB ADD .txt type {}; 11) OMILJENI ADD Gramofon; 12) PIKTOGRAM kafa; 13) POCETAK; 14) TABLICA USB0:<fajl>.csv; 15) QUILL LETTER DH0:l.md; 16) SETENV SAVE myname Vojin; 17) ZBORNO SET Izlet "Trg Republike 1, Beograd"; 18) ASSIGN W: DH0:; 19) foo; 20) PERO MAP DH0:l.md "Kalemegdan, Beograd"; 21) DISC IMAGE DH0:iso/ TO DH0:x.iso.

## 4cf. Podešavanja u jednom fajlu, Polica, staze, vesti, robotski glas, dopis i pošta iz Pera, .xlsx, čuvari ekrana, boje poverenja, Koncert (24. decembar 2026, runda 11)

Sa ISO-om posle S-173. **Zapiši BitLocker ključ pre testa.** Oko 25 minuta. Uključi FAT32 ili exFAT stik.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `RECEPT SAVE`, pa `RECEPT SHOW` | *Recipe: N settings in DH0:neo.recipe*; SHOW ih nabraja (izgled, jezik i ostalo) |
| 2 | `COPY DH0:neo.recipe TO USB0:`, pa na Windows-u otvori neo.recipe u Notepad-u | jedno podešavanje po redu, *ime vrednost* |
| 3 | `POLICA ADD DH0:neo.recipe`, `POLICA`, `POLICA COPY TO USB0:`, `POLICA CLEAR` | polica pokazuje fajl, COPY ga stavlja na stik, CLEAR prazni policu |
| 4 | Stavi .gpx fajl sa telefona ili sata na stik, pa `GPX USB0:<fajl>.gpx` | tačke, dužina u km, uspon u m, vreme i tempo; uporedi sa aplikacijom iz koje je |
| 5 | `ULICE "Knez Mihailova ulica 12 i Main Street 5"` | dve adrese, svaka sa linkom za OpenStreetMap |
| 6 | Sačuvaj RSS izvor kao fajl na stik (u pregledaču: Sačuvaj stranicu kao… na adresi izvora), pa `VESTI USB0:<fajl>.xml` | ime izvora i do 12 naslova |
| 7 | `GOVORI Zdravo Neo` | mali robotski glas kroz zvučnike (USB ili HD Audio); uz `ACCESS CAPTIONS ON` reči se i vide |
| 8 | `PROVERIMODUL BOOT:bin/neodos` | *ELF 64-bit, x86_64, program*, SHA-256, *In the system's list: yes* |
| 9 | `QUILL LETTER USB0:dopis.md`, pa `QUILL EXPORT USB0:dopis.md PDF` | službeni dopis sa današnjim datumom; na Windows-u se PDF otvara spreman za štampu |
| 10 | `QUILL MAIL USB0:dopis.md TO neko@example.org SUBJECT Proba` | USB0:dopis.eml; na Windows-u se otvara u Outlook-u ili Thunderbird-u sa tekstom |
| 11 | Napravi malu tabelu u Excel-u ili LibreOffice-u (brojevi i SUM), sačuvaj kao .xlsx na stik, pa `TABLICA USB0:<fajl>.xlsx` | tabela sa izračunatim zbirom |
| 12 | `TABLICA USB0:<fajl>.xlsx SAVE USB0:nova.xlsx`, otvori nova.xlsx na Windows-u | Excel ili LibreOffice je otvara sa istim brojevima i formulom |
| 13 | `PRAVOPIS IJEKAVSKI`, pa `PRAVOPIS "mleko i reka"`, pa `PRAVOPIS OBA` | označi *mleko → mlijeko* i *reka → rijeka*; OBA opet prihvata oba |
| 14 | `PACK USB0:arhiva.zip DH0:`, pa `DIR USB0:arhiva.zip/` i `TYPE USB0:arhiva.zip/neo.recipe` | arhiva prikazana kao fioka; fajl ispisan iz nje |
| 15 | `CUVAR BOING`, pa `CUVAR TEST` | kockasta lopta skače preko poda sa mrežom; pomeranje miša je prekida; i `CUVAR STARS` i `CUVAR CLOCK`; slika |
| 16 | `CUVAR 1`, pa ostavi računar minut | čuvar se sam uključi |
| 17 | `POVERENJE ON` | obojena traka levo na svakoj naslovnoj traci (plava za Neo prozore, zelena za programe); `POVERENJE OFF` |
| 18 | `GLYPH ON`, pa `NOTIFY Proba` | red malih tačaka uz gornju ivicu Trake zasvetli i kratko trči |
| 19 | `KONCERT ON`, pa `RITAM kick=X...X...X...X... TEMPO=120` | dok svira, ceo ekran je svetlosna predstava; pomeranje miša je prekida |
| 20 | `LOOK FOR hello-window ice`, pa `hello-window` i zatvori njegov prozor | sto postane ICE dok program radi, pa se vrati; `LOOK FOR hello-window OFF` |
| 21 | `VOODOO` i `SLOGAN` | kocka od žica koja se vrti i red o prvim 3D karticama; slogan dana |

Isto kao spisak: 1) RECEPT; 2) recept na Windows-u; 3) POLICA; 4) GPX; 5) ULICE; 6) VESTI; 7) GOVORI; 8) PROVERIMODUL; 9) QUILL LETTER; 10) QUILL MAIL; 11) TABLICA čita .xlsx; 12) TABLICA piše .xlsx; 13) PRAVOPIS IJEKAVSKI; 14) arhiva kao fascikla; 15) CUVAR; 16) čuvar sam; 17) POVERENJE; 18) GLYPH; 19) KONCERT; 20) LOOK FOR; 21) VOODOO i SLOGAN.

## 4ce. Animirani ugao, stanari, zvučni setovi, izgled Papir, vati u Meraču (24. decembar 2026, runda 10, koraci 600 do 611, 620 do 624, 577b, 578b, 579b)

Sa ISO-om posle S-173. **Zapiši BitLocker ključ pre testa.** Oko 20 minuta. Prvo zatvori prozor Prvi koraci da se vidi ugao ispod Merača.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pogledaj ispod Merača (desno) uz Neo srebro | mali prozor u kome se kreće platinasta kugla; slika |
| 2 | `EFFECTS FULL`, pa `EFFECTS CALM`, pa `EFFECTS OFF` | kugla se kreće brzo, pa sporo, pa stoji |
| 3 | `ANIMACIJA yugo`, `ANIMACIJA spit`, `ANIMACIJA roots`, `ANIMACIJA brass`, `ANIMACIJA ql`, pa `ANIMACIJA look` | scena za scenom (gurani Fića, ražanj, ploča, zupčanici, QL boje), pa opet scena izgleda |
| 4 | Prikaz › *Stanar (sledeći)* četiri puta | Dijana na Traci postaje prase, mačka, šimpanza, pa monogram NB; logo levo na Traci prati; slika |
| 5 | Restartuj Neo | izabrani stanar je i dalje tu |
| 6 | `STANAR dijana`, pa izgled Korenje | Dijana sa kapom se vratila |
| 7 | `ZVUCI`, pa `ZVUCI AUTO` | spisak šest setova; AUTO pušta zvuk početka za uključeni izgled (preko USB ili HD Audio zvuka) |
| 8 | `ZVUCI PLAY error ql`, `ZVUCI PLAY mail roots`, `ZVUCI PLAY done brass` | tri različita zvuka: dubok QL bip, marimba, rog |
| 9 | Uz `ZVUCI AUTO` otkucaj `xyzzy` | zvuk greške iz seta izgleda; `ZVUCI OFF` ga opet utiša |
| 10 | `RITAM kick=X...X...X...X... TEMPO=120` | dok svira, ugao se kreće u taktu, okvir zasvetli na taktu i skaču tri male trake |
| 11 | `BEZMREZE ON`, pa `BEZMREZE OFF` | ceo sto postaje crno na beličastom papiru, Dijana to kaže; OFF vraća izgled |
| 12 | `PAPIR ON`, pa `PAPIR OFF` | isti izgled Papir ručno |
| 13 | `KALENDAR UMANJI`, `KALENDAR UMANJI`, `KALENDAR UVECAJ`, pa samo `KALENDAR` | mesec, pa godina, pa opet mesec; samo KALENDAR otvara poslednji nivo |
| 14 | Pogledaj red *Procesi* u Meraču na Threadripper-u | broj vati (na primer *45 W*) ispred broja procesa; uporedi sa `ENERGIJA` |

Isto kao spisak: 1) ugao ispod Merača; 2) efekti menjaju brzinu; 3) scene; 4) stanari; 5) stanar posle restarta; 6) Dijana u Korenju; 7) ZVUCI AUTO; 8) tri seta; 9) zvuk greške; 10) ugao igra uz Ritam; 11) BEZMREZE sa Papirom; 12) PAPIR ručno; 13) zum kalendara; 14) vati u Meraču.

## 4cd. Još deset izgleda, Centrala tema, vremeplov izgleda, kože Gramofona (24. decembar 2026, koraci 317 do 324, 376 do 378, 381, 312, 328, 441, 439, 440, 159)

Uz ISO posle S-173. **Zapiši BitLocker ključ pre testa.** Oko 25 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Prikaz › *Izaberi izgled…* | tri kolone, 27 izgleda, svaki sa malom slikom; slika |
| 2 | Izaberi *Staklo*, pa `GLASS SOLID ON`, pa `GLASS SOLID OFF` | naslovi uzimaju boju stola iza sebe sa svetlim sjajem; SOLID: jedna mirna boja |
| 3 | Izaberi *Retro prozor*, pa `RETRO 31`, `RETRO ME`, `RETRO 95` | tirkizni sto, sivi 3D prozori; 3.1 i 95 tamnoplav naslov, ME prelaz iz tamnoplave u svetloplavu |
| 4 | Izaberi *GEM*, pa `GEM DROP ON` i pređi pokazivačem preko naslova menija | zeleni sto, naslovi sa tačkicama; meniji padaju čim pokazivač dodirne naslov, bez klika; `GEM DROP OFF` vraća klik |
| 5 | Izaberi *Štamparski sto* | sivi sto, beli prozori sa lenjirom u milimetrima ispod svakog naslova |
| 6 | Izaberi *Lila pad* | lila nebo i pod od pločica do horizonta; slika |
| 7 | Izaberi *Turbo crno*, pa `TURBO 16`, pa `TURBO 8` | 8-bit: crno sa crvenom mrežom; 16-bit: tamnoplav sto i hromirani naslovi |
| 8 | Izaberi *Noćnu mačku*, pa `NIGHTCAT PURPLE` | crno i crveno-narandžasto sa teškim ivicama; pa ljubičasto |
| 9 | Win+L kroz *Meki dok*, *Inje*, *MiNT* i *Čisto sivo* | Meki dok svetao i plav, Inje tamno staklo, MiNT sivi 3D sa plavim naslovom; naslovi Čisto sivo svetli gore sa zeleno-sivom linijom |
| 10 | Prikaz › *Centrala tema*, klikni boje u dva reda, pa *Sačuvaj* | boje se menjaju odmah; Neo DOS piše DH0:central.theme; *Natrag* vraća raniji izgled; `THEME LOAD DH0:central.theme` vraća tvoj |
| 11 | Prikaz › *Vremeplov izgleda*, klikni *1985 GEM*, pa `DOBA 2007` | sto postaje GEM, pa Staklo; Dijana imenuje svaki |
| 12 | `GRAMOFON SKIN cdtv`, klikni disk | Gramofon pokazuje crni plejer sa kompakt diskom; okreće se, a mala vizualizacija svira pored *Svira* |
| 13 | ICE izgled i Workbench dok Gramofon svira (`GRAMOFON SKIN look`) | ICE: zelene i crvene trake na crnom; Workbench: copper trake boja |
| 14 | `ACCESS CAPTIONS ON`, pa `CLASH` i `BASIC BEEP 200, 440` | obaveštenje sa zvukom opisanim rečima za svaki |

Isto kao spisak: 1) birač u tri kolone; 2) Staklo; 3) Retro prozor; 4) GEM i meniji na dodir; 5) Štamparski sto; 6) Lila pad; 7) Turbo crno; 8) Noćna mačka; 9) Meki dok, Inje, MiNT, Čisto sivo; 10) Centrala tema; 11) vremeplov; 12) CD koža; 13) vizualizacija; 14) titlovi

## 4cc. Devet novih izgleda, birač izgleda, tvoj pokazivač, veći ekran i tekst, red čitača, auto Vremeplovca, utisci o Pomoći, izvoz iz Pera (23. decembar 2026, koraci 304 do 309, 285, 316, 267, 370, 371, 155 do 158, 365, 369, 194, 195, 197)

Prvo lista 4ca (O programu mora da pokaže ovaj build). Pokreni instalirani Neo osvežen novim fajlovima (INSTALL UPDATE, ili Neo meni › Osveži Neo sa fleša) i ubaci FAT32 ili exFAT stik. **Zapiši BitLocker ključ pre testa** (Windows pokrenut preko Neo menija može da ga traži). Traje oko 30 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Prikaz › *Izaberi izgled…* | dve kolone izgleda (17), svaki sa malom živom slikom stola i prozora u svojim bojama; slika |
| 2 | Izaberi *Spectrum* (ili `SETENV SAVE look spectrum`) | cijan okvir oko stola, naslovi prozora sa četiri obojene pruge; Dijana kaže *Probaj CLASH* |
| 3 | `CLASH` | nekoliko sekundi okvir pokazuje pruge učitavanja sa kasete i boje stola se sudaraju u kvadratima, pa se smiri |
| 4 | Win+L više puta | posle Kontrasta idu Ambient, AmigaOS 4, Workbench (tkani sto), AROS, Zlatni ormar, GEOS (sto sa tačkicama, naslovi sa linijama), Spectrum, SymbOS, Sivi Office 2000, pa nazad Neo Silver; Dijana imenuje svaki |
| 5 | ICE izgled, pa `ICE STIPPLE ON` | sto dobija QL šaru tačkica; pokazivač je zelen sa tamnom ivicom; `ICE STIPPLE OFF` skida tačkice |
| 6 | `POINTER THEME OFF`, pa `POINTER THEME ON` | OFF: bela strelica u svakom izgledu; ON: pokazivač opet u bojama izgleda (zlatan u Zlatnom ormaru, narandžast u Workbench-u) |
| 7 | Prikaz › *Uređivač pokazivača* | mreža 12 x 19 polja i pokazivač u 1x, 2x, 3x; klik menja polje: prazno, ivica, telo; *Sačuvaj* i novi pokazivač se kreće po stolu; slika |
| 8 | Restartuj Neo, pa `POINTER SHOW`, pa `POINTER RESET` | tvoj pokazivač je tu posle starta; SHOW ispisuje mrežu i red POINTER SAVE; RESET vraća nacrtanu strelicu |
| 9 | `ACCESS SCALE 150`, pa `ACCESS SCALE 300`, pa `ACCESS SCALE 100` | na 150 sve (prozori, tekst, Traka, Dijana) je za pola veće; 300 se svodi na koliko ekran dozvoljava (180 % na 1920 x 1080) i Dijana to kaže; 100 nazad na normalno |
| 10 | `ACCESS READER ON`, pomeri pokazivač preko Trake, prozora, sata, Dijane | red na dnu kaže šta je ispod pokazivača (*Traka: Neo DOS*, *Sat*, ...); `ACCESS READER OFF` ga sklanja |
| 11 | `ACCESS TEXT 2`, pa `ACCESS TEXT 1` | slova u Neo DOS-u duplo veća (manje kolona), pa opet normalna |
| 12 | `ACCESS LARGE ON`, pa `ACCESS LARGE OFF` | ON: razmera, tekst i pokazivač krupni odjednom; OFF: vraćaju se ranija podešavanja |
| 13 | `BACKUP DH0:` (sa stikom: `BACKUP DH0: TO USB0:`) | dok piše, mali auto prolazi dnom ekrana; sa Prikaz › Efekti › Isključeno i dalje se vidi, ali mirno |
| 14 | Pomoć › *Pomoć za ceo sistem*, otvori temu, klikni *Nije pomoglo · Did not help* | Dijana se zahvaljuje; `HELP FEEDBACK` pokazuje tu temu sa datumom; `HELP REVIEW` ispisuje spisak pregleda |
| 15 | `PERO NEW usb0:probni.md`, pa `PERO VIEW usb0:probni.md` | novi Markdown fajl sa naslovom, podebljanim tekstom i listom; VIEW ga pokazuje uređenog, bez oznaka |
| 16 | `PERO EXPORT usb0:probni.md PDF`, `… EPUB`, `… HTML` | tri fajla na stiku; na Windows-u PDF se otvara u pregledaču (A4, broj strane), HTML u pregledaču, EPUB u bilo kom programu za e-knjige (i na telefonu); slika |
| 17 | `PERO MODE usb0:probni.md HTML` | novi probni.html pored njega; .md ostaje |

Isto kao spisak: 1) birač u dve kolone; 2) Spectrum; 3) CLASH; 4) Win+L kroz nove izglede; 5) ICE tačkice i zeleni pokazivač; 6) POINTER THEME; 7) uređivač pokazivača; 8) tvoj pokazivač posle restarta; 9) ACCESS SCALE; 10) red čitača; 11) ACCESS TEXT; 12) ACCESS LARGE; 13) auto tokom BACKUP-a; 14) Nije pomoglo; 15) PERO NEW i VIEW; 16) PDF, EPUB, HTML; 17) PERO MODE

## 4cb. Brzi panel, poništi i ponovi, jedna pretraga, Šta sad?, podešavanja ovog programa, tri strane, sat na listiće i brojčanik, manje animacija, izgled Starke, budžet brzine, sat na Traci po tvojoj zoni, nema više „Lite" (23. decembar 2026, koraci 919, 920, 921, 922, 923, 991, 992, 993, 996, 998)

Pokreni instalirani Neo osvežen novim fajlovima (INSTALL UPDATE ili Neo meni › Osveži Neo sa fleša). Prvo pogledaj Neo meni › O sistemu: datum builda mora biti 23. decembar 2026 ili kasniji, inače nadogradnja nije stigla na disk. Traje oko 20 minuta. **Zapiši BitLocker ključ za oporavak pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Restartuj i gledaj meni za start (GRUB i Neo loader) | Nijedna stavka ni naslov ne kaže *Lite*; stavke kažu *Neo Boing Platinum OS* |
| 2 | Klikni malo dugme pored sata na Traci, pa **Win+A** | Brzi panel se otvara i zatvara: Wi-Fi, Bluetooth, zvuk, tiho, Ne uznemiravaj, izgled, jezik, ćirilica/latinica, efekti; klik na sam sat i dalje pokazuje datum |
| 3 | `QUICK mute on`, `QUICK dnd on`, pa `NOTIFY test` | *Tiho: uključeno*, *Ne uznemiravaj: uključeno*; obaveštenje ne iskače; `QUICK dnd off` ih vraća |
| 4 | `RENAME RAM:a RAM:b` (prvo napravi `RAM:a` sa `ECHO >RAM:a zdravo`), pa **Win+U** na stolu, pa **Win+R** | Poništi vraća staro ime, ponovi novo; `UNDO LIST` pokazuje korake |
| 5 | `SETENV SAVE look ice`, pa `UNDO` | Izgled se vraća na prethodni |
| 6 | **Win+Space**, ukucaj `pristupacnost` (bez kvačica), Enter | `FIND ALL` pokazuje podešavanja Pristupačnosti, temu pomoći i komande; isto sa `приступачност` |
| 7 | `TYPE RAM:nema`, pa `WHATNOW` i `WHATNOW DO` | Jedna mirna rečenica (*Fajl ne postoji*) i jedna predložena radnja, koju `WHATNOW DO` izvršava |
| 8 | Otvori Gramofon, desni klik na naslov prozora › *Podešavanja ovog programa*, pa **Win+,** (zarez) | Oba otvaraju podešavanja Gramofona (`PREFS HERE Gramophone`) |
| 9 | `DESK PAGES 3`, `DESKPAGE 1`, `DESKPAGE 3`, klikni traku strana | Traka *Rad · Omiljeno · Igra* na stolu; strana se menja klikom i komandom; `DESK PAGES 1` je sklanja |
| 10 | `CLOCK DIGITAL`, `METER GAUGES ON`, otvori Merač | Pločica sata pokazuje sat na listiće; Merač pokazuje brojčanik za procesor; `CLOCK ANALOG` i `METER GAUGES OFF` vraćaju |
| 11 | `EFFECTS`, `EFFECTS MORE`, otvori i zatvori prozor, `EFFECTS FEWER` | *Animacije: manje* podrazumevano; sa MORE pokret je duži i živahniji; FEWER je miran i kratak |
| 12 | **Win+L** dok ne dođe izgled *Starke*, ili `SETENV SAVE look starke` | Belo sa jakom crvenom, debela slova, ravno; restart: izgled ostaje |
| 13 | `TZ Europe/Belgrade`, pogledaj sat na Traci | Traka pokazuje lokalno vreme (zimi sat ispred UTC-a); red sa datumom kaže *(lokalno)* |
| 14 | `SPEED`, pa `SPEED BUDGET` | Vremena ovog starta (kernel, sto, prompt) pored granica; *u budžetu* ili koje je preko; slika |
| 15 | `INSTALL GROUPS` | Izbor kaže *Malo*, nigde *Lite* |

Isto kao spisak: 1) Nijedna stavka ni naslov ne kaže Lite; 2) Brzi panel se otvara i zatvara: Wi-Fi, Bluetooth, zvuk, tiho, Ne uznemiravaj, izgled, jezik, ćirilica/latinica, efekti; 3) Tiho: uključeno, Ne uznemiravaj: uključeno; 4) Poništi vraća staro ime, ponovi novo; 5) Izgled se vraća na prethodni; 6) `FIND ALL` pokazuje podešavanja Pristupačnosti, temu pomoći i komande; 7) Jedna mirna rečenica (Fajl ne postoji) i jedna predložena radnja, koju `WHATNOW DO` izvršava; 8) Oba otvaraju podešavanja Gramofona (`PREFS HERE Gramophone`); 9) Traka Rad · Omiljeno · Igra na stolu; 10) Pločica sata pokazuje sat na listiće; 11) Animacije: manje podrazumevano; 12) Belo sa jakom crvenom, debela slova, ravno; 13) Traka pokazuje lokalno vreme (zimi sat ispred UTC-a); 14) Vremena ovog starta (kernel, sto, prompt) pored granica; 15) Izbor kaže Malo, nigde Lite.
## 4ca. Popravke iz testa S-172 (23. decembar 2026)

**Prvo proveri koji Neo je na disku.** Na slikama iz testa O sistemu kaže *test build 2026-12-17, d182127*: to je build pre S-172, pa USB zvuk (korak 689) i Dijanina dobrodošlica (korak 899) još nisu stigli na tvoj disk, a lista 4bz još nije probana. Osveži Neo novim fajlovima (`INSTALL UPDATE` ili Neo meni › *Osveži Neo sa fleša*), pa ova lista. **Zapiši BitLocker ključ za oporavak pre testa.** Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Neo meni › *O sistemu* | *test build* sa datumom i kodom ovog ISO-a, ne *2026-12-17, d182127*; slika |
| 2 | Levi Alt + Shift, pa pusti oba | raspored na Traci se menja kad pustiš tastere (ne više čim ih pritisneš) |
| 3 | Shift + levi Alt + desni Alt, drži 2 sekunde, pa pusti | topli restart; raspored tastature ostaje isti (ranije je Shift+Alt+Alt menjao raspored) |
| 4 | Ctrl+Alt+Del (Del iznad strelica), drži 2 sekunde, pa pusti | Neo snima stanje i restartuje se; kratak pritisak namerno ne radi ništa (korak 697); ako ne: `BOOTLOG keys`, slika |
| 5 | Pogledaj Merač, red DISK | zauzeto / ukupno za Neo particiju: ukupno je veličina particije (oko 230 GB na tvom disku), ne više 458.8/685.1 |
| 6 | Klik na X na Neo DOS-u | Neo DOS se zatvori (radi dalje kao ljuska sistema); Neo meni › Neo DOS ga opet otvara (promenjeno u 4ds) |
| 7 | Izgled *Ја волим Србију*, pa Neo Silver; i jezik ENG | Dijanina rečenica *…на ћирилици, бре.* je cela u balončiću; balončić je širok koliko tekst, a duže rečenice idu u dva reda |
| 8 | Dva brza klika na **dugme Neo DOS-a na Traci dole** (ne u prozor) | prozor dođe napred i raširi se preko radne površine; opet dva klika ga vraćaju |
| 9 | Gore *Prikaz › Jezik* | jezik se menja (stavka je u meniju *Prikaz*, ranije zvanom Izgled) |
| 10 | Povuci Neo DOS za naslovnu traku do leve ivice ekrana i pusti | prozor zauzme levu polovinu; ako opet pokrije ceo ekran i ode izvan njega, Win+Shift+P (slika na stik) i `BOOTLOG` |
| 11 | Pogledaj traku menija gore desno | dugme za jezik (**S·E**, ENG, SRP, СРП) je sada tamo, odvojeno od rasporeda tastature (US/SR/СР) dole na Traci; klik menja jezik kao ranije |
| 12 | Neo meni › *Domar* | nema više reda *idle*; dole piše *Procesor zauzet: N %* (u mirovanju blizu 0 %) |

Isto kao lista: 1) O sistemu pokazuje novi build; 2) Alt+Shift menja raspored kad pustiš; 3) Shift+Alt+Alt držan 2 s restartuje bez promene rasporeda; 4) Ctrl+Alt+Del držan 2 s; 5) DISK pokazuje Neo particiju; 6) X na Neo DOS-u i Dijanino objašnjenje; 7) ceo tekst u balončiću; 8) dupli klik na dugme na Traci; 9) Prikaz › Jezik; 10) prozor na levoj ivici zauzme polovinu; 11) jezik gore desno; 12) Domar pokazuje zauzeće procesora.

## 4bz. USB zvuk, testiranje sa beleškama na stiku, slika ekrana tasterom, Dijanina dobrodošlica i odjava, kalendar, energija, Dan bez mreže, pravopis, tablica, Neo BASIC (18. decembar 2026, koraci 689, 691, 898, 899, 900, 274, 218, 215, 578, 579, 577, 759, 761, 258, 260, 263, 264, 265, 503, 235)

Pokreni instalirani Neo osvežen novim fajlovima (INSTALL UPDATE ili Neo meni › Osveži Neo sa fleša). Prvo uključi USB stik FAT32 ili exFAT: tamo idu rezultati i slike. USB zvuk ploče (Realtek ALC1220-VB na WRX80) ili bilo koje USB slušalice neka budu uključeni kao inače. Traje oko 25 minuta. **Zapiši BitLocker ključ za oporavak pre testa.**

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `USB`, pa `SOUND` | Red *USB sound (USB Audio Class, played by Neo: step 689)* za zvučni uređaj; `SOUND` imenuje USB kartu sa UAC 1 ili 2, kanalima, bitovima i frekvencijom; slika oba |
| 2 | `SOUND TEST`, `SOUND TEST LEFT`, `FRULA` | Čuješ zvonce, pa samo levu stranu, pa frulu, sa USB zvuka; ako ne: `SOUND WHY` i `BOOTLOG usb` (slika) |
| 3 | `TALAS OPEN samples:rege-ritam-75.wav`, pa `TALAS PLAY` | Ritam svira preko USB zvuka |
| 4 | `TESTER KRENI`: P, F sa komentarom, S, pa Q | Zadatak po zadatak, komentar ostaje; na kraju *Written to USB0:tester-results.txt* i *.md*; otvori TXT na Windows-u: red po zadatku sa tvojom beleškom i zbirom |
| 5 | `TESTER PASS 3 radi`, `TESTER NOTE 4 nisam stigao`, `TESTER EXPORT` | *Note for 4: ...*; fajlovi na stiku osveženi |
| 6 | Pritisni **Win+Shift+P** na stolu | Dijana kaže gde je slika: *USB0:t/grab-NNN.bmp*; na Windows-u se BMP otvara i pokazuje sto |
| 7 | **Win+Shift+R**, sačekaj 10 s, pa opet **Win+Shift+R** | Snimanje počinje, pa staje; kadrovi su na stiku |
| 8 | `GRAB TO DH0`, Win+Shift+P, `GRAB TO AUTO` | Dok je podešeno, slika ide u DH0:t/; AUTO opet prvo bira USB0: |
| 9 | Restartuj Neo | Na startu Dijanina dobrodošlica dve sekunde (*Dobar dan! Dijana te čeka.* po satu); prvi prozor kaže *Zdravo! Ja sam Dijana...* sa tasterima, nema više reči o jezgru |
| 10 | Neo meni › *Odjavi se…* (ili `ODJAVA`) | *Odjavljuješ se. Vidimo se!* sa Dijanom, pa ekran za zaključavanje; Enter (ili tvoj PIN) otvara i Dijana opet pozdravlja |
| 11 | `GOODBYE OFF`, restart, pa `GOODBYE ON` | Dok je isključeno nema dobrodošlice; vraća se kad je uključeno |
| 12 | `KALENDAR`, `KALENDAR GODINA`, `PRAZNICI 2027` | Ovaj mesec, danas u zagradama, praznici sa zvezdicom, radni dani; godina sa radnim danima po mesecu; pravoslavni Vaskrs 2027. 2. maja, Praznik rada pomeren na 4. maj |
| 13 | `ENERGIJA`, pa `ENERGIJA CENA 9,5` i `ENERGIJA 5` | Na Threadripper-u: *The processor draws now: NN.N W (AMD RAPL...)* (SR: *Procesor sada troši*) i cena meseca po tvojoj ceni; slika |
| 14 | `BEZMREZE ON`, `NTP`, `NOTIFY zdravo`, `BEZMREZE OFF` | NTP čeka (*Dan bez mreže: mreža odmara*), NOTIFY ćuti; posle OFF oba rade |
| 15 | Napiši tekst sa *neznam* i *predpostavka* (WRITE ili fajl na stiku), `PRAVOPIS <fajl>`, pa `PRAVOPIS <fajl> ISPRAVI` | Obe greške nađene sa ispravnim oblikom; fajl ispravljen, stari kao .old |
| 16 | CSV iz Excel-a sa `;` i ćelijom `=SUM(B2:B4)` na stiku, `TABLICA usb0:<fajl>.csv` | Tabela sa zbirom do pare; `TABLICA ... SAVE usb0:out.csv` se otvara u Excel-u sa vrednostima |
| 17 | `BASIC DIM A(3) : A(2) = 5 : MAT PRINT A`, `BASIC BEEP 300, 440` | *0 0 5 0*; kratak pisak sa USB zvuka |
| 18 | Neo BASIC program na stiku sa `DEFine PROCedure`, `REPeat ... EXIT`, `OPEN_NEW #1` i `PRINT #1`; pa `BASIC RENUM usb0:<fajl> 100 10` | Radi i piše svoj fajl; RENUM ga prenumeriše i menja GOTO brojeve |
| 19 | `DIR DH0: > usb0:dir.txt`, `DIR DH0: \| GREP s`, `ISECCI` | Spisak u fajlu, filtrirani redovi, poslednji isečci |
| 20 | `DISC MOUNT <.iso na stiku>`, `DIR CD0:`, `EJECT` | Slika diska kao CD0:, njeni fajlovi, pa izbačena |
| 21 | Meni za start instaliranog diska | Novi red *Neo, profil Minimum (kad start ne uspe)* |
| 22 | `STARTUP` | Svaka start skripta sa *ran, N ms* (SR *pokrenuta, N ms*) |

Isto kao spisak: 1) USB zvuk nađen; 2) zvonce, levo, frula; 3) Talas na USB-u; 4) TESTER KRENI na stik; 5) PASS, NOTE, EXPORT; 6) Win+Shift+P; 7) Win+Shift+R; 8) GRAB TO; 9) dobrodošlica na startu; 10) Odjava; 11) GOODBYE OFF; 12) kalendar; 13) energija; 14) Dan bez mreže; 15) pravopis; 16) tablica; 17) nizovi i BEEP; 18) procedure, fajlovi, RENUM; 19) > i |, ISECCI; 20) CD0:; 21) Minimum u meniju za start; 22) vreme start skripti.

## 4by. Zaštita stranica, nivo računara, Neo Zen, redovi na startu, čišćenje, uskršnja jaja, Neo BASIC (17. decembar 2026, koraci 497, 498, 500, 501, 503, 401 do 404, 408, 390, 391, 840, 417, 585, 273, 235, 255, 259, 261)

Pokreni instalirani Neo osvežen novim fajlovima. Traje oko 15 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `PROFILE` | Red *Page protection: NX on, global kernel pages on, SMEP on, UMIP on, SMAP not yet; 1 GiB pages: N in use*; na Threadripper-u sve četiri *on* i oko 60 stranica od 1 GiB; slika |
| 2 | Koristi sto nekoliko minuta (prozori, Neo DOS, Gramofon) | Ništa što je radilo ne staje i ne zamrzava se; ako se desi, pokreni jednom sa `neo.noprotect` (meni za pokretanje, `e`) i javi šta se promenilo |
| 3 | `NIVO` (EN `LEVEL`) | Red po delu (Procesor, Memorija, Disk, Grafika, Ekran) sa Minimum, Optimalno ili Maksimum; na Threadripper-u: Procesor Maksimum, Memorija Maksimum, Disk Optimalno, Grafika Minimum (još nema GPU drajvera), Ekran Optimalno; slika |
| 4 | `LEVEL SET gfx opt`, `LEVEL`, pa `LEVEL SET all auto` | Grafika pokazuje *Optimalno (postavljeno)*, pa se vraća |
| 5 | `LEVEL CHECK`, restart, pa opet `LEVEL CHECK` | Prvo *Hardver je zapamćen*, pa *Hardver je isti kao prošli put* |
| 6 | Meni za pokretanje (sa fleša): *Neo Boing Platinum OS: Minimum profile (effects off, this once)* | Neo DOS kaže *Minimalni profil za ovaj start*; nema efekata; sledeći običan start ih vraća |
| 7 | Ekran za pokretanje, nekoliko startova | Povremeno red Neo Zen-a (*Neo Zen 3: korisnik ima kontrolu.*) ili *Retro, ali spreman za budućnost.*; `ZEN` daje svih deset redova |
| 8 | Neo meni › O sistemu | Ispod verzije: *Retro, ali spreman za budućnost* |
| 9 | `TASKS GROUPS` (ili `ZADACI GRUPE`) | *Sistem*, *Tvoji programi* i *U pozadini* sa zadacima i vremenom procesora |
| 10 | `STARTUP ADD echo zdravo`, `STARTUP LIST`, `STARTUP OFF 1`, restart, `STARTUP ON 1` | Red je na spisku; isključen se ne pokreće na startu; uključen opet radi |
| 11 | `CLEAN` (ili `CISTI`), pa `CLEAN DO` | Prvo spisak sa veličinama, ništa obrisano; pa *Obrisano: N fajlova* |
| 12 | `GALAKSIJA`, `GURAJ`, `STAFETA`, `PLAVIVOZ`, `SAMOUPRAVA ver`, `ROBI`, `PLAN`, `MEGABIT`, `SPUTNIK` | Svako se odigra u Neo DOS-u; SAMOUPRAVA usvaja i pokreće `VER` |
| 13 | `BASIC PRINT INSTR("Đurđevdan","đ"); VAL("41")+1` i program sa `ON ERROR GOTO` (docs/NEO-BASIC) | *442*; greška je uhvaćena, `ERR`, `ERL`, `ERR$` i `RESUME NEXT` rade |
| 14 | Traka menija: *Nivo računara*, *Šta se pokreće na startu*, *Domar › Čišćenje*, *Grupe zadataka*, *Neo Zen*; `PREFS FIND nivo` | Svaka radi; Podešavanja imaju red za nivo |

Isto kao lista: 1) PROFILE zaštita stranica; 2) svakodnevni rad; 3) NIVO; 4) LEVEL SET; 5) LEVEL CHECK; 6) Minimalni profil u meniju za pokretanje; 7) Zen redovi na startu; 8) moto u O sistemu; 9) TASKS GROUPS; 10) STARTUP uređivač; 11) CLEAN; 12) uskršnja jaja; 13) Neo BASIC; 14) meniji i Podešavanja.

## 4bx. Fontovi, mapa zvuka, Wi-Fi i režim aviona, fotokopija od skenova, meke ivice prozora (17. decembar 2026, koraci 631, 887, 626, 753, 696)

Pokreni instalirani Neo osvežen novim fajlovima. Traje oko 10 minuta. Za red 1 stavi TrueType font sa Windowsa (na primer `C:\Windows\Fonts\arial.ttf`) na FAT32 fleš.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `MOUNT`, pa `FONTOVI USB0:arial.ttf` (EN `FONTS`) | *Arial Regular, ..., N znakova, ... KB* i *Ima sva srpska slova, latinicu i ćirilicu.* (ili slova koja nedostaju) |
| 2 | `SOUND MAP` | *Mapa zvuka (Podešavanja › Zvuk › Mapa):*, red po programu sa žicom do karte 1 i njenim imenom |
| 3 | `SOUND MAP ritam 2`, `SOUND MAP SAVE pesma`, `SOUND MAP ritam 1`, `SOUND MAP LOAD pesma` | Ritam 8 prelazi na kartu 2 i vraća se sa sačuvanim projektom (treba dve karte, na primer na ploči i USB) |
| 4 | `WIFI` | *Wi-Fi adapteri:* sa imenom kartice ako ploča ima Wi-Fi (*... nađen; drajver dolazi u koraku 625*), inače *Nema Wi-Fi adaptera*; *Režim aviona: isključen*; slika |
| 5 | `WIFI AVION ON`, restart, `WIFI`, pa `WIFI AVION OFF` | *Režim aviona: uključen* ostaje posle restarta |
| 6 | Kopiraj JPEG sliku dokumenta (na primer slika lične karte sa telefona, lice i poleđina) na fleš, pa `COPY PRT: USB0:lice.jpg USB0:poledjina.jpg IDCARD` | *COPY: lična karta, lice i poleđina na jednoj strani (A4, 1 kop.) upisano u RAM:copy.pcl (N bajtova PCL).* |
| 7 | `COPY PRT: USB0:lice.jpg TWOUP` i `COPY PRT: USB0:lice.jpg DARKER COPIES 2 TO RAM:c.pcl` | *IDCARD i TWOUP traže dva skena*; drugi se upisuje sa *tamnije, ... 2 kop.* |
| 8 | Prikaz › Efekti › Puno, otvori dva prozora | Zaobljeni prozori sada imaju meku svetlu ivicu unutra gore i levo i tamnu desno i dole; slika |
| 9 | Meni na traci sa *Fontovi (FONTS)*, *Mreža › Wi-Fi (WIFI)*, *Gramofon › Mapa zvuka*; `PREFS` | Neo DOS pokreće svaku; Podešavanja imaju *Fontovi*, *Wi-Fi i režim aviona*, *Mapa zvuka* |

Isto kao lista: 1) FONTOVI na Windows fontu; 2) SOUND MAP; 3) pomeri žicu, SAVE i LOAD; 4) WIFI; 5) režim aviona posle restarta; 6) kopija lične karte; 7) TWOUP i DARKER; 8) meke ivice prozora; 9) meniji i Podešavanja.

## 4bw. Spas tabele particija (17. decembar 2026, korak 364)

Pokreni Neo **sa stika** (ISO). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut preko Neo menija za start može da ga traži). Za sačuvanu tabelu treba FAT32 fleš. Traje oko 10 minuta. Na tvom računaru su dovoljni `PROVERI` i `SACUVAJ`; `POPRAVI` i `VRATI` pišu tabelu, pa ih probaj samo na rezervnom disku.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `PART`, pa `SPAS GPT PROVERI nvme` (EN `RESCUE GPT CHECK nvme`) | *GPT on NVME: ... sectors*, *First copy (start of the disk): good*, *Backup copy (end of the disk): good*, *Both copies are good and the same.*; slika |
| 2 | `MOUNT`, pa `SPAS GPT SACUVAJ nvme USB0:gpt-nvme.neogpt` | *The partition table of NVME (N partitions, disk ...) is saved in USB0:gpt-nvme.neogpt*; na Windows-u fajl ima oko 17 KB |
| 3 | `SPAS GPT POPRAVI nvme` (bez potvrde) | Dva reda *!! Ovo piše tabelu particija diska...* i ništa se ne piše |
| 4 | Traka menija › Alati › *Spas tabele particija (SPAS)* | Neo DOS pokreće `RESCUE GPT CHECK nvme` |
| 5 | (samo rezervni disk) `SPAS GPT VRATI <disk> USB0:gpt-<disk>.neogpt DA <disk>` | *The partition table of ... is back as saved*; sa fajlom drugog diska: *... wrong disk* |

Isto kao lista: 1) SPAS GPT PROVERI; 2) SACUVAJ na stik; 3) POPRAVI bez potvrde ne piše ništa; 4) stavka menija; 5) VRATI samo na rezervnom disku.

## 4bv. Štampanje bez drajvera: PCL XL, IPP, stanje štampača, skeniranje (17. decembar 2026, koraci 630, 711, 721, 751, 752)

Pokreni instalirani Neo osvežen novim fajlovima. Traje oko 15 minuta. Slanje samom štampaču dolazi u sledećem delu, pa se poslovi pišu u fajlove; na Windows-u možeš da pošalješ fajl štampaču da proveriš.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `STAMPAJ TEST U RAM:t.pxl XL` | *PRINT: 1 strana probne strane ... upisano u RAM:t.pxl (N bajtova PCL XL)* |
| 2 | `STAMPAJ TEST U RAM:t.pwg IPP` | *... (N bajtova IPP i PWG rastera)*; to je format za HP LaserJet MFP M139-M142 |
| 3 | Priključi M139-M142 (ili drugi štampač) preko USB-a, pa `PRINTERS` i `USB` | Štampač sa svojim Device ID-jem; `USB` kaže *printer, IPP over USB (driverless)* za M139-M142; slika |
| 4 | `WRITE RAM:s.txt CODE=41000`, pa `PRINTSTATUS RAM:s.txt` | *Štampač (PJL): stao, treba ti pažnja* i *Nema papira: dodaj papir u ladicu.* |
| 5 | `SKENIRAJ POSAO U RAM:j.xml BOJA PDF`, pa `TYPE RAM:j.xml` | *posao za eSCL skener (300 dpi, u boji, PDF) upisan u RAM:j.xml*; XML koji Neo šalje skeneru |
| 6 | Traka menija › Prikaz › *Štampači › Probna strana (PCL XL)*, *(IPP)*, *Stanje* | Neo DOS pokreće svaku |
| 7 | (po želji, na Windows-u) kopiraj `t.pxl` na stik i pošalji ga PCL 6 LaserJet-u (`copy /b t.pxl \\localhost\<deljeni štampač>`) | Srpska probna strana sa č, ć, đ i ćirilicom; slika |

Isto kao lista: 1) PCL XL fajl; 2) IPP fajl; 3) USB štampač prepoznat; 4) PRINTSTATUS; 5) SKENIRAJ POSAO; 6) stavke menija; 7) po želji štampa sa Windows-a.

## 4bu. Podešeno za ovaj PC: procesor, grafička kartica, HDR (17. decembar 2026, koraci 629, 633, 634)

Pokreni instalirani Neo osvežen novim fajlovima. Traje oko 5 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `PROFILE` (ili Traka menija › Prikaz › *Profil procesora*) | *CPU family 0x17, model 0x31 ...: AMD Zen 2 (Ryzen 3000/4000, Threadripper 3000, EPYC Rome)* i *x86-64 level: v3; tuned: v3 build; 4-core CCX ...*; slika |
| 2 | `GFX CARD` (ili Prikaz › *Profil grafičke kartice*) | *Kartica: 8086:e20b Intel Arc B580*, *Porodica: Intel Xe2 (Battlemage)*, najbolji mod, 10 bita, HDR, AV1, *Resizable BAR: koristi se kad je uključen u BIOS-u*; slika |
| 3 | `GFX EDID`, pa `GFX` | Sa HDR monitorom red *HDR: PQ (HDR10) ..., up to N nits, BT.2020 colours*; bez njega nema HDR reda |
| 4 | `BOOTLOG HDR` | *Self-test: HDR from the EDID ok (PQ true, HLG true, 603 nits, BT.2020 true)* |

Isto kao lista: 1) PROFILE sa Zen 2 i v3; 2) GFX CARD sa Arc B580; 3) HDR red od monitora; 4) HDR samoprovera.

## 4bt. Kamera, Biblioteka znanja, polica Riznice (17. decembar 2026, koraci 738, 741, 748, 879)

Pokreni instalirani Neo osvežen novim fajlovima. Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Priključi USB veb kameru, pa `KAMERA` (EN `CAMERA`) | Njen red *webcam (USB Video Class ...)*, *Slika stiže sa UVC drajverom*, *Kamera je isključena za sve programe.* |
| 2 | `KAMERA DOZVOLI snaps`, `KAMERA`, `KAMERA ZABRANI snaps` | *Kameru smeju da koriste: snaps*, pa *snaps više ne sme da koristi kameru.*; spisak ostaje i posle restarta |
| 3 | `ZNANJE BOOT:tools/neo-znanje.zim` (EN `KNOW`) | *ZIM 6.1, N unosa*, *Glavna strana: Neo: programi i priručnik* |
| 4 | `ZNANJE BOOT:tools/neo-znanje.zim FIND kalk`, pa `... READ Renewal` | Nađen *Kalkulator*; strana Renewal kao tekst |
| 5 | (po želji) Kiwix ZIM sa download.kiwix.org na stiku: `ZNANJE USB0:<ime>.zim` i `FIND` | Njegova veličina i nađeni naslovi; `READ` kaže *compressed with zstd (the decoder comes next)* |
| 6 | `RIZNICA` (EN `TREASURY`), `RIZNICA DODAJ office`, `RIZNICA`, `RIZNICA UKLONI office` | Polica sa *[Instalirano]* i *[Dodaj]*; Kancelarija prelazi između njih; Osnovno ne može da se ukloni |
| 7 | Traka menija › Prikaz › *Kamera i dozvole*, *Biblioteka znanja*; `PREFS privatnost`, `PREFS uredjaji` | Svaka se pokreće; Podešavanja pokazuju *Kamera: ko sme da je koristi* i *Stanje štampača* |

Isto kao lista: 1) veb kamera prepoznata; 2) KAMERA DOZVOLI i ZABRANI; 3) ZNANJE; 4) FIND i READ; 5) pravi Kiwix fajl; 6) polica Riznice; 7) meniji i Podešavanja.

## 4bs. Prijava greške iz Kosača, meniji u kolonama, ZIP sa sažimanjem (17. decembar 2026, koraci 772, 813)

Pokreni instalirani Neo osvežen novim fajlovima. Traje oko 5 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `RUN crash` | Prozor Kosača sa pet dugmadi; *Prijavi* kuca `BUGREPORT Guru Meditation #... crash` i prijava je u RAM:bug-report.txt |
| 2 | Otvori prvi meni trake menija (onaj dugački) | Prikazan je u kolonama i svaka stavka može da se klikne, i poslednje (ranije su izlazile ispod ekrana) |
| 3 | `PACK RAM:t.zip BOOT:s/`, `ZIP LIST RAM:t.zip` | Fajl spakovan sa *deflate* (manji nego ranije); na Windows-u se ZIP otvara |

Isto kao lista: 1) dugme Prijavi; 2) dugački meniji u kolonama; 3) ZIP sa deflate.

## 4br. Obnova: šta donosi osvežavanje, diferencijalno osvežavanje, povratak (17. decembar 2026, koraci 279, 280, 342)

Pokreni **instalirani** Neo. **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut preko Neo menija za start može da ga traži). Stavi novi `neo-update.tar` (ili `neo-update-delta.tar`) na FAT32 fleš. Traje oko 15 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `MOUNT`, pa `OBNOVA` (EN `RENEWAL`) | *Obnova*, *Instalirano na nvme: ...*, *Sada radi: ...*, *Fajl: USB0:neo-update...*, *Nova verzija*, *Šta je novo* (nekoliko redova), pa red po fajlu: *isto* ili *menja se* sa veličinom |
| 2 | Neo meni › *Obnova (šta donosi osvežavanje)* | Neo DOS pokreće `RENEWAL` |
| 3 | `OBNOVA DO` (ili Neo meni › *Obnova › Osveži*) | Fajlovi osveženi; sa delta fajlom *... napravljen od instaliranog: preneto N KiB umesto M KiB*; *Ranija verzija je sačuvana pored (prev-*)* |
| 4 | Restart sa diska | Novi build u `VER`; tvoji fajlovi i podešavanja su tu |
| 5 | Ponovo `OBNOVA` | *Ranija verzija za povratak*, i *Instalirani Neo je već ova verzija* |
| 6 | `OBNOVA BACK` (ili `INSTALL BACK nvme`, Neo meni › *Obnova › Vrati raniju verziju*) | *Vraćam na: ...*, *Pročitano nazad: SHA-256 svakog fajla se slaže*, *Neo na nvme je vraćen na raniju verziju* |
| 7 | Restart sa diska | Raniji build u `VER`; ponovo `OBNOVA BACK` ide napred |

Isto kao lista: 1) OBNOVA pokazuje osvežavanje; 2) stavka menija; 3) OBNOVA DO; 4) restart; 5) već ova verzija; 6) OBNOVA BACK; 7) restart, raniji build.

## 4bq. Zaključan ekran, ostava, alokator za realno vreme (17. decembar 2026, koraci 768, 771, 777)

Pokreni instalirani Neo osvežen novim fajlovima (4br). Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pritisni **Win+Shift+L** | Zaključan ekran: sat, Dijana spava, *Pritisni Enter*; Enter ga otvara (PIN još nije zadat) |
| 2 | `ZAKLJUCAJ PIN 2468` (EN `LOCK`), pa Win+Shift+L | Tačka za svaku otkucanu cifru; pogrešan PIN kaže koliko pokušaja; 2468 i Enter otvara |
| 3 | Pet pogrešnih PIN-ova | *Sačekaj 30 s*; tasteri do tada ništa ne rade |
| 4 | `LOCK STATE`, `LOCK PIN OFF` | *Ekran: otvoren; PIN: zadat*, pa *PIN-a više nema* |
| 5 | U prozoru Neo DOS-a klikni red, pa drugi red | Redovi su označeni; Ctrl+V ih kuca u komandnu liniju |
| 6 | `OSTAVA Zdravo, ljubav i Džem`, `OSTAVA CYRILLIC`, `OSTAVA LATIN` (EN `CLIP`) | *Здраво, љубав и Џем*, pa opet latinica |
| 7 | `DIR BOOT:`, pa `CLIP LAST`, `CLIP SAVE RAM:dir.txt`, `TYPE RAM:dir.txt` | Ceo spisak u fajlu |
| 8 | `BOOTLOG TLSF` | *Self-test: TLSF real-time allocator ok (512 blocks x 8 rounds ...)* sa najgorim vremenima; fotografija |

Isto kao lista: 1) Win+Shift+L; 2) PIN; 3) pet pogrešnih pokušaja; 4) LOCK STATE i PIN OFF; 5) označi redove i Ctrl+V; 6) OSTAVA na oba pisma; 7) CLIP LAST i SAVE; 8) red TLSF samoprovere.

## 4bp. F1 pomoć, JPEG fotografije, DreamCatcher Beleške (17. decembar 2026, koraci 733, 739, 821)

Kopiraj dve-tri fotografije sa telefona ili aparata (JPEG, manje od 16 MB) na fleš. Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Otvori Kalkulator, pritisni **F1** | Neo DOS dolazi napred sa kratkom pomoći za Kalkulator |
| 2 | `HELP PROGRAMS`, pa Pomoć › *Ovaj program (F1)* | Spisak strana pomoći po programu; pomoć prozora u prvom planu |
| 3 | `JPEG TEST` | *prosečna razlika od libjpeg-a ... (OK)*, *Sličica: 64 x 48 (OK)*, *Pola fajla: odbijeno (OK)* |
| 4 | `MOUNT`, `JPEG USB0:<foto>.jpg` | Veličina, *4:2:0*, *osnovni*, *Cela slika se čita, dekodirana za N ms*; progresivna fotografija kaže *progresivni JPEG (dolazi kasnije)* |
| 5 | `JPEG USB0:<foto>.jpg U DH0:foto.qoi`, pa `THUMB DH0:foto.qoi` i `THUMB USB0:<foto>.jpg` | *Upisano kao QOI*, pa dve sličice |
| 6 | `DRAWER USB0:` | Fotografije manje od 2 MB se vide kao male slike (veće za sada kao ikone) |
| 7 | Pritisni **Win+D** bilo gde, otkucaj *Kupi hleb*, Enter | Neo DOS sa otkucanim `note `; *Beleška 1 je u Prijemnom* |
| 8 | `ZABELEZI Позови Ђорђа`, `NOTE TASK 1`, `NOTE DONE 1`, `NOTE FIND djordja`, `NOTE LIST` | Ćirilična beleška nađena sa *djordja*; *[x] Kupi hleb* |
| 9 | Neo meni › *DreamCatcher › Beleške (Win+D)* | Neo DOS pokreće `NOTE LIST` |

Isto kao lista: 1) F1; 2) HELP PROGRAMS; 3) JPEG TEST; 4) tvoja fotografija; 5) u QOI i sličice; 6) Fioka; 7) Win+D; 8) beleške, zadaci, pretraga; 9) stavka menija.

## 4bo. Štampanje na HP LaserJet: koji je štampač, srpska probna strana (17. decembar 2026, prvi delovi koraka 708, 709, 710)

Tvoj **HP LaserJet MFP M139-M142** preko USB kabla. Traje oko 10 minuta. Napomena: ovaj model je najverovatnije *bez drajvera* (PWG raster, URF, PCLm), pa Neo na njega još ne može da štampa (IPP Everywhere, korak 241); ovaj test je o tome da ga pronađe.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Štampač uključen, USB uključen, pa pokreni Neo; `BOOTLOG printer` | *USB port N: printer, Device ID: MFG:HP;MDL:...;CMD:...*; fotografija reda |
| 2 | `STAMPACI` (EN `PRINTERS`) | Tvoj štampač, *dvosmerni* ili *IPP preko USB-a*, jezici, *U tabeli LaserJet-a: MFP M14x*, *Prima: bez drajvera ...*; fotografija |
| 3 | `PRINTERS ID MFG:HP;MDL:LaserJet Pro M404dn;CMD:PCL,PJL,PCLXL;` | *Prima: PCL 5e i PCL 6 sa PJL: Neo štampa sam* |
| 4 | `STAMPAJ PROBA U DH0:probna.pcl` (EN `PRINT TEST TO`), `PRINT TEST TO DH0:test.pcl EN` | *1 strana probne strane ... upisano* |
| 5 | Kopiraj `probna.pcl` na Windows; ako imaš bilo koji PCL LaserJet (škola, kancelarija), pošalji ga direktno (`copy /b probna.pcl \\racunar\stampac`) | Jedna strana: oba pisma, *Ђурђевдан, Šećer, Džep*, skala sive, okvir na ivici strane |
| 6 | Neo meni › *Štampači*, *Štampači › Probna strana (PCL)* | Neo DOS ih pokreće |

Isto kao lista: 1) BOOTLOG printer; 2) STAMPACI; 3) PRINTERS ID; 4) probna strana; 5) strana na PCL štampaču, ako ga imaš; 6) stavke menija.

## 4bn. Jedan fajl nazad iz rezervne kopije, srpska imena komandi, prijava greške (17. decembar 2026, koraci 363, 814, 813)

Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `BACKUP USB0:` (fleš), pa promeni jedan svoj fajl na DH0: | Fajl rezervne kopije |
| 2 | `RESTORE USB0: SAMO <taj fajl>` | *Samo: ...*, jedan red *menja se*, i komanda sa `ONLY` i datumom za kucanje |
| 3 | Otkucaj tu komandu sa datumom | Vraća se samo taj fajl; povratna karta je zapisana |
| 4 | `RESTORE USB0: PROGRAM talas` | Samo podešavanja Talasa (`envarc/talas...`) |
| 5 | `KOMANDE` | Tabela: latinica, ćirilica, engleski (*KOPIRAJ КОПИРАЈ COPY*) |
| 6 | `KOPIRAJ BOOT:README U RAM:r.txt`, `ПРИКАЖИ RAM:r.txt`, `OBRIŠI RAM:r.txt SILOM` | Kopirano, prikazano, obrisano, kao COPY, TYPE, DELETE |
| 7 | `PRIJAVI Meni se zamrzne posle F1` (EN `BUGREPORT`), `TYPE RAM:bug-report.txt` | *Izveštaj o grešci je u RAM:bug-report.txt i DH0:bug-report.txt*; u fajlu su verzija, procesor, poslednji zaustavljeni program i kraj BOOTLOG-a, nijedan tvoj fajl |
| 8 | Pomoć › *Prijavi grešku…* | Neo DOS pokreće `BUGREPORT` |

Isto kao lista: 1) BACKUP; 2) RESTORE SAMO; 3) sa datumom; 4) RESTORE PROGRAM; 5) KOMANDE; 6) srpske komande; 7) PRIJAVI; 8) stavka menija.

## 4bm. Čvorišta Podešavanja i direktni linkovi, meka senka (17. decembar 2026, koraci 789, 790, prvi deo 696)

Traje oko 5 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `PREFS CVORISTA` (EN `PREFS HUBS`) | Osam čvorišta: Izgled, Zvuk, Mreža, Jezik i tastatura, Ekran i napajanje, Uređaji, Korisnik i profili, Privatnost i bezbednost |
| 2 | `PREFS izgled`, `PREFS look` | Laki izbori čvorišta Izgled, i *Još… PREFS look JOS* |
| 3 | `PREFS izgled JOS` | Napredni se otvore u istom spisku |
| 4 | `PREFS look/goodbye`, `PREFS privacy/pin` | Samo to podešavanje (direktan link) |
| 5 | Pogledaj prozor u izgledu Silver, pa `SETENV look ice` | Silver: meka senka koja bledi; ICE: tvrda, četvrtasta senka; fotografija oba |

Isto kao lista: 1) PREFS CVORISTA; 2) čvorište; 3) JOS; 4) direktni linkovi; 5) meka senka.

## 4bl. Neo test kutija na Windowsu, uputstvo za programe (17. decembar 2026, koraci 811, 734)

Na Windowsu 10 ili 11, sa instaliranim QEMU-om za Windows (qemu.weilnetz.de). Traje oko 15 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Raspakuj `neo-testbox.zip`, dupli klik na `neo-testbox.bat` | QEMU prozor, Neo meni za start, pa radni sto |
| 2 | U prozoru: `SETENV SAVE look srbija`, zatvori QEMU, pokreni ponovo | Izgled Srbija ostaje (fajl-disk od 2 GB čuva DH0:) |
| 3 | Otvori `guide/html-sr/PROGRAMS.sr.html` (ili `PROGRAMS.html`) | Uputstvo za radni sto i osnovne programe, iste strane kao F1 |

Isto kao lista: 1) test kutija se pokreće; 2) podešavanja ostaju; 3) uputstvo za programe.

## 4bk. Sat sa mreže, vremenska zona, ROUTE i TRACE, skripte događaja (17. decembar 2026, koraci 250, 770)

Pokreni **instalirani** Neo, osvežen novim `neo-update.tar` (Neo meni › *Osveži Neo sa fleša*). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut preko Neo menija za start može da ga traži). LAN kabl uključen (Intel LAN na WRX80). Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `ROUTE` | Tvoja mreža (na primer 192.168.1.0/24), *default* tvoj ruter, DNS |
| 2 | `NSLOOKUP pool.ntp.org` | Adresa |
| 3 | `NTP` | *NTP: pool.ntp.org ... UTC* i koliko je sat odstupao (*ispravljeno*) |
| 4 | `TZ Europe/Belgrade`, `DATE` | Red UTC, pa lokalno vreme sa *CET* (zimi) |
| 5 | `TRACE 1.1.1.1` | Tvoj ruter kao skok 1, pa još skokova (neki mogu biti `*`) |
| 6 | `ECHO echo Zdravo od starta >DH0:s/on-start`, `ECHO echo Laku noc >DH0:s/on-shutdown`, `EVENTS` | Oba *ima skriptu* |
| 7 | Restartuj Neo | *Događaj start (DH0:s/on-start)*, pa *Zdravo od starta*; pri gašenju *Laku noc* pre pozdrava |
| 8 | `ECHO echo Stik je tu >DH0:s/on-stick`, uključi stik, `MOUNT USB0 USB0 1` (ili kako `MOUNT` pokaže) | Posle montiranja *Stik je tu* |
| 9 | `EVENTS OFF`, restart | Nema redova događaja; `EVENTS ON` ih vraća |
| 10 | Neo › *Alati › Sat sa mreže (NTP)* i *Alati › Skripte događaja (EVENTS)* | Neo DOS pokreće `NTP` i `EVENTS` |

Isto kao lista: 1) ROUTE; 2) NSLOOKUP; 3) NTP; 4) TZ i DATE; 5) TRACE; 6) skripte događaja; 7) događaji start i gašenje; 8) događaj stik; 9) EVENTS OFF; 10) stavke menija.

## 4bj. ZIP arhive, zdravlje diska, red Generalka u VER (17. decembar 2026, koraci 772, 763, 765)

Pokreni **instalirani** Neo, osvežen novim `neo-update.tar` (Neo meni › *Osveži Neo sa fleša*). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut preko Neo menija za start može da ga traži). Pomaže ZIP napravljen na Windows-u (desni klik › *Send to › Compressed folder*, do 2 MB) na stiku. Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `DISKHEALTH` | Model tvog NVMe diska (na WRX80 disk sa kog Neo radi), temperatura, potrošeno od veka, sati, presuda; slika molim |
| 2 | `PACK DH0:s.zip DH0:s/`, `ZIP LIST DH0:s.zip` | *PACK: ... files*; spisak sa veličinama i *stored* |
| 3 | Kopiraj `DH0:s.zip` na stik, otvori ga na Windows-u | Windows ga otvara i pokazuje fajlove |
| 4 | Tvoj Windows ZIP: `ZIP LIST USB0:<fajl>.zip`, `UNPACK USB0:<fajl>.zip TO DH0:raspakovano/`, `DIR DH0:raspakovano/` | Članovi sa *deflate*; svaki *CRC u redu*; fajlovi su tu |
| 5 | `ZIP TYPE USB0:<fajl>.zip <neki .txt unutra>` | Tekst na ekranu |
| 6 | `VER` | Poslednji red: *Izdanje: nove funkcije (svako četvrto je Generalka, samo popravke)* |
| 7 | Neo › *Alati › ZIP arhive (ZIP)* i *Alati › Zdravlje diska (DISKHEALTH)* | Neo DOS pokreće `ZIP` i `DISKHEALTH` |

Isto kao lista: 1) DISKHEALTH; 2) PACK i LIST; 3) Windows otvara Neov ZIP; 4) Windows ZIP raspakovan; 5) ZIP TYPE; 6) VER; 7) stavke menija.

## 4bi. Stare kodne strane, Podešavanja rečima drugih sistema, beleške uz fajlove (17. decembar 2026, koraci 248, 762, 764)

Pokreni **instalirani** Neo, osvežen novim `neo-update.tar` (Neo meni › *Osveži Neo sa fleša*). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut preko Neo menija za start može da ga traži). Pomaže stari tekst sa Windows-a na stiku (Notepad *Save as* ANSI sa srpskim slovima, ili stari .txt iz devedesetih). Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `CHARSETCONVERT LIST` | Osam skupova: UTF-8, CP1250, CP1251, ISO-8859-2, ISO-8859-5, CP852, CP855, YUSCII |
| 2 | `ECHO Čačak Šabac >DH0:u.txt`, `CHARSETCONVERT UTF8 CP1250 DH0:u.txt DH0:w.txt`, `CHARSETCONVERT AUTO UTF8 DH0:w.txt` | *Pretvoreno ... 0 znakova bez mesta*; *izgleda kao CP1250*, pa `Čačak Šabac` |
| 3 | Tvoj stari Windows tekst: `CHARSETCONVERT GUESS USB0:<fajl>.txt`, pa `CHARSETCONVERT AUTO UTF8 USB0:<fajl>.txt DH0:novo.txt`, `TYPE DH0:novo.txt` | Pravi skup (CP1250 za latinicu, CP1251 za ćirilicu); slova č ć š ž đ ili ćirilica ispravna |
| 4 | `PREFS wallpaper`, `PREFS control panel sound`, `PREFS ease of access`, `PREFS bežična` | Svaka kaže koju Neo reč znači i pokazuje podešavanja koja odgovaraju |
| 5 | `PREFS nešto što ne postoji` | *U Podešavanjima i Naprednim podešavanjima nema ...* |
| 6 | `FILENOTE DH0:u.txt "moj prvi tekst"`, `DIR DH0:u#?` | Ispod u.txt: `: moj prvi tekst` |
| 7 | `FILENOTE FIND prvi`, `FILENOTE LIST`, `FILENOTE DH0:u.txt ""` | Beleška nađena; na spisku; *beleška uklonjena* |
| 8 | Neo › *Alati › Beleške fajlova (FILENOTE)* i *Alati › Kodne strane (CHARSETCONVERT)* | Neo DOS pokreće `FILENOTE LIST` i `CHARSETCONVERT LIST` |

Isto kao lista: 1) skupovi; 2) UTF-8 u CP1250 i nazad; 3) tvoj stari Windows tekst; 4) PREFS drugim rečima; 5) ništa nađeno; 6) FILENOTE i DIR; 7) FIND, LIST, uklanjanje; 8) stavke menija.

## 4bh. Skripte na AmigaDOS način: šabloni, tvoje dodele, IF blokovi (17. decembar 2026, koraci 245, 246, 247)

Pokreni **instalirani** Neo, osvežen novim `neo-update.tar` (Neo meni › *Osveži Neo sa fleša*). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut preko Neo menija za start može da ga traži). Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `COPY ?`, `ASSIGN ?`, `DISC ?` | Po jedan red šablona, `COPY FROM/A,TO/A` |
| 2 | `DIR BOOT:[a-m]#?`, `DIR BOOT:[~a-m]#?` | Samo imena od a do m; pa sva ostala |
| 3 | `MAKEDIR DH0:posao` (ili `ECHO x >DH0:posao/x`), `ASSIGN POSAO: DH0:posao/`, `ASSIGN POSAO: RAM: ADD`, `ASSIGN` | Na kraju spiska *Tvoje dodele*: `POSAO: DH0:posao/ + RAM:` |
| 4 | `ECHO zdravo >RAM:r.txt`, `TYPE POSAO:r.txt` | `zdravo` (nađeno na drugom mestu) |
| 5 | `ASSIGN SAVE`, restartuj Neo, `TYPE POSAO:x` | *1 dodela u ENVARC:assigns*; posle restarta POSAO: i dalje radi |
| 6 | `ASSIGN C: DH0:` | *pripada sistemu i ne menja se* |
| 7 | Sa `ECHO ... >>DH0:sk` napravi skriptu: `ask Dalje?`, `if warn`, `echo DA`, `else`, `echo NE`, `endif`; pa `EXECUTE DH0:sk`, odgovori `d` | `DA`; pokreni opet i odgovori `n`: `NE` |
| 8 | Dodaj `skip kraj`, `echo preskočeno`, `lab kraj`, `failat 10`, `type nema`, `echo posle`; pokreni | Nema *preskočeno*; *nema: nema takvog fajla*, pa *skripta staje posle reda ...*, nema *posle* |
| 9 | `TYPE nema`, `IF FAIL ECHO palo`, `RC` | `palo`, pa `RC 0` (ECHO je uspeo) |
| 10 | Neo › *Alati › Moje dodele (ASSIGN)* | Neo DOS pokreće `ASSIGN` |

Isto kao lista: 1) šabloni; 2) obrasci [a-m]; 3) ASSIGN ADD; 4) drugo mesto; 5) SAVE preživi restart; 6) sistemska imena zaštićena; 7) ASK i IF/ELSE; 8) SKIP, FAILAT; 9) IF FAIL i RC; 10) stavka menija.

## 4bg. Komande iz MorphOS-a, zamrzavanje programa, neo: linkovi (17. decembar 2026, koraci 776, 769, 773)

Pokreni **instalirani** Neo, osvežen novim `neo-update.tar` (Neo meni › *Osveži Neo sa fleša*). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut preko Neo menija za start može da ga traži). Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `HASH BOOT:README`, `HASH BOOT:README CRC32` | Red SHA256 i red CRC32 |
| 2 | `TIMEIT SYSCHECK` | SYSCHECK, pa *TIMEIT: n.nn s* |
| 3 | `PATHPART BASE DH0:muzika/pesma.wav`, `PATHPART EXT DH0:muzika/pesma.wav` | `pesma`, pa `wav` |
| 4 | `TEE RAM:ver.txt VER`, `TYPE RAM:ver.txt` | VER na ekranu, pa isti tekst iz fajla |
| 5 | `REQUESTSTRING "Kako se zoveš?" VAR=ime`, otkucaj ime, pa `ECHO $ime` | `ime = <tvoje ime>`, pa tvoje ime |
| 6 | `REQUESTCHOICE "Neo" "Kafa?" "da\|ne\|možda"`, otkucaj `2` | `choice = 2 (ne)` |
| 7 | `NEWER RAM:ver.txt BOOT:README`, `WAITFOR RAM:ver.txt`, `QUOTE a "b"` | *je noviji od*; *je tu*; `"a *"b*""` |
| 8 | `BATTERY`, `NETSTAT` | Pošteno: baterija se još ne čita; tvoj LAN red, *Veze: nijedna otvorena* |
| 9 | `RUN hello-window &`, `FREEZE hello-window`, `FREEZE`, `THAW hello-window` | *is paused*; spisak ga pokazuje kao *paused*; *runs again* |
| 10 | `LINK PREFS zvuk`, pa otkucaj `neo:prefs/zvuk`; `neo:dos/ver` | `neo:prefs/zvuk`; podešavanja zvuka; VER |
| 11 | Neo › *Zamrzni program (FREEZE)* i *Alati › Napravi link (LINK)* | Neo DOS pokreće `FREEZE` i `LINK` |

Isto kao lista: 1) HASH; 2) TIMEIT; 3) PATHPART; 4) TEE; 5) REQUESTSTRING; 6) REQUESTCHOICE; 7) NEWER, WAITFOR, QUOTE; 8) BATTERY, NETSTAT; 9) FREEZE i THAW; 10) neo: linkovi; 11) stavke menija.

## 4bf. Slike diskova u oba smera, šta je na disku, O Putniku (17. decembar 2026, prvi delovi koraka 869, 870, 876)

Pokreni **instalirani** Neo, osvežen novim `neo-update.tar` (Neo meni › *Osveži Neo sa fleša*). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut preko Neo menija za start može da ga traži). Pomaže FAT32 ili exFAT stik (korak 526). Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `SAMPLES MAKE`, `DISC IMAGE DH0:samples/ TO DH0:semplovi.iso LABEL=Semplovi` | *Image made ... 13 files* (na srpskom *Napravljena slika*), red sa SHA-256 |
| 2 | `DISC INFO DH0:semplovi.iso`, `DISC LIST DH0:semplovi.iso` | *ISO 9660 (2048)*, ime SEMPLOVI, Joliet, *Disk sa podacima*; 13 fajlova sa pravim imenima |
| 3 | `COPY DH0:semplovi.iso USB0:`, otvori ga na Windows-u (dupli klik) | Windows ga montira i pokaže 13 WAV fajlova |
| 4 | Stavi na stik bilo koji ISO sa Windows-a (Linux ISO, sam Neo ISO), `DISC INFO USB0:<fajl>.iso` | Njegov oblik, ime i veličina |
| 5 | `DISC CHECK USB0:<fajl>.iso <njegov SHA-256 sa sajta>` | *Zbir se SLAŽE* (velike slike pokazuju korake od 10 %) |
| 6 | Ako imaš svoj DVD-Video ISO (kamera, kućni video): `DISC INFO USB0:<dvd>.iso` | *DVD-Video: N naslova, najviše poglavlja: M* |
| 7 | Mali BIN/CUE (ispod 4 MB): `DISC CONVERT USB0:<x>.cue TO DH0:x.iso` | *Pretvoreno ... sektora od 2048 bajtova* |
| 8 | `DISC BURN`, `DISC PLAY` | Pošteni odgovori: šta narezivanje i puštanje čekaju, bez ključeva |
| 9 | `PUTNIK` i `PUTNIK BALL`; Pomoć › *O Putniku (Voyager)* | Platinasta kugla od slova, *U spomen na Olivera Wagnera. Hvala Davidu Gerberu.* |
| 10 | Neo › *Slike diskova (DISC)* | Neo DOS pokreće `DISC` |

Isto kao lista: 1) DISC IMAGE; 2) INFO i LIST; 3) Windows je otvara; 4) INFO tvog ISO-a; 5) CHECK sa zbirom; 6) DVD-Video naslovi; 7) CONVERT BIN-a; 8) pošteni BURN i PLAY; 9) Putnik; 10) stavka menija.

## 4be. Talas: markeri, pregled uživo, mnogo fajlova odjednom (17. decembar 2026, korak 867, drugi deo)

Pokreni **instalirani** Neo, osvežen novim `neo-update.tar` (Neo meni › *Osveži Neo sa fleša*). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut preko Neo menija za start može da ga traži). Zvučnici uključeni (na WRX80 zvuk može da kaže *no codec*: tada važi samo tekst). Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `RITAM TEMPO=90 BARS=4`, `TALAS REGION strofa 0 3s`, `TALAS REGION refren 3s 6s`, `TALAS MARK drop 4500`, `TALAS MARKS` | Tri reda: strofa, drop, refren sa vremenima |
| 2 | `TALAS PLAY refren` | Svira samo refren |
| 3 | `TALAS TRY ECHO 300 60 AT strofa` | *Pregled, ništa nije promenjeno*, strofa sa ehom, vrh posle efekta |
| 4 | `TALAS BYPASS`, pa `TALAS APPLY` | Isti deo bez eha; pa *Primenjujem na ceo zvuk* |
| 5 | `TALAS SAVE DH0:pesma.wav`, `TALAS OPEN DH0:pesma.wav`, `TALAS MARKS` | *3 markera i regiona*, isti spisak |
| 6 | `TALAS SPLIT DH0:delovi/`, `DIR DH0:delovi/` | strofa.wav i refren.wav |
| 7 | `SAMPLES MAKE`, `TALAS BATCH DH0:samples/*.wav NORMALIZE` | Traka `[####....] n/12` za svaki fajl, pa *12 gotovo* |
| 8 | Kopiraj `DH0:pesma.wav` na stik i otvori ga u Audacity-ju na Windows-u | Markeri i regioni su tu kao oznake |
| 9 | Prikaz › Gramofon › *Markeri i regioni (Talas)* | Neo DOS pokreće `TALAS MARKS` |

Isto kao lista: 1) regioni i marker; 2) sviraj region; 3) TRY; 4) BYPASS, APPLY; 5) snimljeno sa markerima; 6) SPLIT; 7) BATCH; 8) Audacity ih čita; 9) stavka menija.

## 4bd. Telefon kao ARM tester; profili brzine za kreativne programe (17. decembar 2026, koraci 873 i 845)

Deo A na PC-ju (instalirani Neo, osvežen novim `neo-update.tar`). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut preko Neo menija za start može da ga traži). Deo B na Android telefonu (na primer Nothing Phone 2a ili Redmi Turbo 5 Max). Traje oko 15 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | PC: `BENCH APPS` | *Ovaj računar: ... MiB RAM, 24 jezgara, GPU klasa ...: profil Snažan* (Threadripper sa 64 GB), podešavanja za NeoPhoto, Inkscape i NeoFilm |
| 2 | PC: `BENCH APPS SAVE`, pa `GETENV appspeed` | *strong* |
| 3 | Telefon: instaliraj Termux sa F-Droid-a, `pkg install qemu-system-aarch64-headless unzip` | Instalirano |
| 4 | Telefon: raspakuj NBPOS-ARM zip iz Download-a, `sh start-neo-arm.sh` | Zbirovi provereni, `BOOT:>` posle par sekundi |
| 5 | Telefon: `VER`, `HELP`, `BENCH`, `ENDCLI` | Odgovori; Neo se završava |
| 6 | Telefon: `cat neo-arm-report.txt \| head` | Model telefona i verzija Androida na vrhu, pa sesija |

Win taster: telefon u QEMU-u nema PC tastaturu, pa se prečice sa Win tasterom proveravaju samo na PC-ju.

Isto kao lista: 1) BENCH APPS; 2) BENCH APPS SAVE; 3) Termux i QEMU; 4) start na telefonu; 5) VER, HELP, BENCH; 6) fajl izveštaja.

## 4bc. Talas, Ritam 8, Kiselina 3 i semplovi (17. decembar 2026, koraci 867, 871 i 872)

Pokreni **instalirani** Neo, osvežen novim `neo-update.tar` (Neo meni › *Osveži Neo sa fleša*). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut preko Neo menija za start može da ga traži). Zvučnici ili slušalice na zadnjem zelenom priključku (na WRX80 je Realtek na USB-u, pa HD Audio može da kaže *no codec*: tada važe samo stavke sa tekstom). Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `RITAM PLAY` | Osnovni ritam, dva takta na 120 BPM: bas bubanj, doboš, hi-hat |
| 2 | `RITAM TEMPO=90 kick=X.....x...x..... snare=....X.......X... hat=x.x.x.x.x.x.x.xx PLAY` | Rap ritam |
| 3 | `KISELINA PLAY` | Kiseli bas (akcenti i klizanja) |
| 4 | `TALAS VIEW`, `TALAS FADE OUT 500 S`, `TALAS PLAY` | Talas u tekstu; kraj se meko utišava |
| 5 | `TALAS UNDO`, `TALAS SAVE DH0:bas.wav` | Jedan korak nazad; fajl snimljen |
| 6 | `SAMPLES MAKE`, `DIR SAMPLES:` | 12 WAV fajlova i CREDITS.txt |
| 7 | `SAMPLES dub-sirena`, `TALAS ECHO 300 50`, `TALAS PLAY` | Sirena sa ehom |
| 8 | Kopiraj WAV iz Windowsa na stik, `TALAS OPEN USB0:<fajl>.wav`, `TALAS PLAY 0 5s` | Pet sekundi tvog fajla (stereo postaje mono) |
| 9 | Prikaz › Gramofon › *Uredi zvuk (Talas)* i *Ritam 8* | Neo DOS pušta `TALAS`, pa `RITAM PLAY` |

Isto kao lista: 1) RITAM PLAY; 2) rap ritam; 3) KISELINA PLAY; 4) pogled i utišavanje; 5) vraćanje i snimanje; 6) SAMPLES MAKE; 7) sirena sa ehom; 8) tvoj WAV; 9) stavke menija.

## 4bb. Neo BASIC, katalozi vodiča i šta da instaliram (17. decembar 2026, koraci 865, 866 i 878)

Pokreni **instalirani** Neo, osvežen novim `neo-update.tar` (Neo meni › *Osveži Neo sa fleša*). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut preko Neo menija za start može da ga traži). Traje oko 5 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `BASIC FOR I=1 TO 5: PRINT I;" ";: NEXT: PRINT` | *1 2 3 4 5* |
| 2 | `BASIC DOS "VER"` | Red sa verzijom Neo DOS-a |
| 3 | Neo › *Alati › Neo BASIC* | Neo DOS pokazuje kako se koristi BASIC |
| 4 | `VODIC CATALOG zvuk` | Tri fajla u DH0:catalogs/ |
| 5 | `LOCALE CATALOG sound.sr-Cyrl title`, pa `TYPE DH0:catalogs/sound.sr-Latn.catalog` | *title: Звук*; srpski tekstovi vodiča za zvuk |
| 6 | `INSTALL GROUPS`, `INSTALL GROUPS music,games`, pa `INSTALL PLAN` | Osam grupa; tvoj izbor sa veličinom; plan pokazuje *Grupe programa* |
| 7 | Neo › *Šta da instaliram (grupe)* | Neo DOS pušta `INSTALL GROUPS` |

Isto kao lista: 1) BASIC petlja; 2) DOS u BASIC-u; 3) stavka menija; 4) VODIC CATALOG; 5) čitanje kataloga; 6) INSTALL GROUPS i plan; 7) stavka menija.

## 4ba. Izgledi, jezik i radnje programa kao biblioteke (17. decembar 2026, koraci 862 do 864)

Pokreni **instalirani** Neo, osvežen novim `neo-update.tar` (Neo meni › *Osveži Neo sa fleša*). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut preko Neo menija za start može da ga traži). Traje oko 5 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `LOOK`, pa `LOOK srbija` | Osam izgleda, *<- sada* pored tvog; Ja volim Srbiju sa bojama, *Dijana (opanci)*, pljuckavica, zvuci drveta |
| 2 | Win+L kroz sve izglede | Svaki izgled izgleda isto kao pre (boje su prešle u neo-look.library); fotografija dva izgleda |
| 3 | `LOCALE` | Današnji datum latinicom, ćirilicom i engleski, sa danom u nedelji |
| 4 | `LOCALE PLURAL 21`, `LOCALE PLURAL 14`, `LOCALE CASES Traka` | *21 fajl*, *14 fajlova*; Traka, Trake, Traci, Traku... |
| 5 | `LUX`, pa `LUX desk effects calm` | 14 radnji; *LUX desk effects: EFFECTS calm* i efekti se menjaju |
| 6 | Prikaz › *Jezik i datumi*; Neo › *Alati › Radnje programa* | Neo DOS pušta `LOCALE`, pa `LUX` |

Isto kao lista: 1) LOOK; 2) svi izgledi isti kao pre (fotografija); 3) LOCALE; 4) množina i padeži; 5) LUX; 6) dve stavke menija.

## 4az. Nevidljivi vodič, nastavi i vrati, vodič od onoga što si uradio (17. decembar 2026, koraci 856 do 858)

Pokreni **instalirani** Neo, osvežen novim `neo-update.tar` (Neo meni › *Osveži Neo sa fleša*). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut preko Neo menija za start može da ga traži). Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `VODIC jezik` | Oba pitanja *(već poznato)* (jezik i tastatura su sačuvani); samo plan |
| 2 | `VODIC jezik ALL` | Oba pitanja ponovo |
| 3 | `VODIC izgled`, odgovor `roots`, ostalo Enter; pa `VODIC UNDO` | Radni sto postaje Roots, pa se vraća izgled koji je bio |
| 4 | `VODIC zvuk`, odgovori na profil, pa `x`; restartuj PC; `VODIC` pa `VODIC RESUME` | *Prekinut vodič čeka*; RESUME počinje od sledećeg pitanja |
| 5 | `SETENV SAVE effects full`, `GOODBYE OFF`, pa `VODIC MAKE FROM=HISTORY AS=moj`, `VODIC moj PRETEND` | *Vodič napravljen: DH0:guides/moj.guide*; plan ima oba reda |
| 6 | `VODIC zvuk` na WRX80 | *Zvučna karta* je *(već poznato)* samo gde HD Audio ima kodek; na WRX80 se pita (zvuk je na USB-u, korak 689) |

Isto kao lista: 1) poznati odgovori se ne pitaju; 2) ALL; 3) UNDO; 4) RESUME posle restarta; 5) MAKE iz HISTORY; 6) zvučna karta poznata ili ne.

## 4ay. Vodič kao skripta, odgovori unapred, šabloni, uređaji (17. decembar 2026, koraci 855, 859, 860)

Pokreni **instalirani** Neo, osvežen novim `neo-update.tar` (Neo meni › *Osveži Neo sa fleša*). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut preko Neo menija za start može da ga traži). Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `VODIC ?` | Šablon `NAME,LEVEL/K,PRETEND=PROBA=TRY/S,...` |
| 2 | `VODIC izgled SCRIPT SAVE=DH0:izgled.answers`, odgovori na pitanja | Plan, *Kao Neo DOS skripta* sa SETENV, EFFECTS i GOODBYE, *Odgovori sačuvani*; izgled se menja |
| 3 | `VODIC izgled ANSWERS=DH0:izgled.answers` | Bez pitanja; isti izgled ponovo |
| 4 | `DIR DH0: #?.answers` | `izgled.answers` |
| 5 | `HW` | Na WRX80: Arc B580 pod Grafika, LAN pod Mreža, NVMe i SATA pod Diskovi, USB uređaji; fotografija |
| 6 | `HW WATCH 20`, uključi USB stik, izvuci ga | `+ USB port …` pa `- USB port …`, *2 promene* |
| 7 | `HW SENSORS` | Temperatura Threadrippera |
| 8 | `HW foo`, `VODIC izgled LEVEL` | Ista vrsta greške, sa brojem |
| 9 | Traka menija › Neo › *Uređaji (HW)* | Neo DOS pušta `HW` |

Isto kao lista: 1) VODIC ?; 2) SCRIPT i SAVE; 3) ANSWERS bez pitanja; 4) DIR #?; 5) HW (fotografija); 6) HW WATCH sa stikom; 7) HW SENSORS; 8) greške; 9) Neo › Uređaji.

## 4ax. Neo Vodič: vodiči, tri nivoa, proba (17. decembar 2026, koraci 852 do 854)

Pokreni **instalirani** Neo, osvežen novim `neo-update.tar` (Neo meni › *Osveži Neo sa fleša*). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut preko Neo menija za start može da ga traži). Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Traka menija › Neo › *Alati › Vodiči…* | Neo DOS pušta `WIZARD`: jezik, izgled, zvuk, instalacija i nivo |
| 2 | `VODIC zvuk PRETEND`; Enter, `9`, `2`, `<`, `1`, `no` | `9` se odbija, `<` vraća jedno pitanje, pa *Plan:* i *Proba (PRETEND): ništa nije promenjeno.* |
| 3 | `WIZARD look LEVEL=ESSENTIAL`, odgovor `roots` | Pita samo izgled; radni sto postaje Roots, efekti mirno, ekrani za rastanak uključeni |
| 4 | `WIZARD language LEVEL=EXPERT`, odgovor `lang=sr kbd=sr` | Jedna strana sa dva pitanja; Neo DOS na srpskom, srpska tastatura |
| 5 | `WIZARD LEVEL EXPERT`, restart, `WIZARD LEVEL` | *Ekspert* ostaje |
| 6 | `PREFS FIND vodic` | *Vodiči (Vodi me) i njihov nivo* |

Isto kao lista: 1) Alati › Vodiči…; 2) proba vodiča za zvuk sa pogrešnim odgovorom i nazad; 3) izgled na nivou Pitaj samo bitno; 4) jezik na nivou Ekspert; 5) nivo ostaje; 6) PREFS FIND.

## 4aw. Zvučne karte, ekrani za rastanak i LIBSTAT (17. decembar 2026, koraci 868, 875, 861)

Pokreni **instalirani** Neo, osvežen novim `neo-update.tar` (Neo meni › *Osveži Neo sa fleša*). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut iz Neo menija za start može da ga traži). Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `SOUND CARDS` u Neo DOS-u | Sve karte sa brojem: na WRX80 HD Audio ploče sa *no codec*, HDMI i DisplayPort zvuk Arc B580, i *USB zvuk (USB Audio Class)* (ALC1220-VB) sa *korak 689*; slika |
| 2 | `SOUND WHY` | Provere redom; na WRX80: *nema kodek iza sebe* i *Zvuk ove ploče je na USB-u ... korak 689*; slika |
| 3 | Na računaru gde zvuk radi (ili kasnije na WRX80): `SOUND TEST LEFT`, pa `SOUND TEST RIGHT` | Zvonce samo iz levog zvučnika, pa samo iz desnog |
| 4 | Traka menija › Neo › *Zvučne karte* | Neo DOS dolazi napred i pokreće `SOUND CARDS` |
| 5 | `GOODBYE TEST` | Dve sekunde: Dijana sklupčana i *Dijani je žao što odlaziš · Dijana is sad to see you go*; pa opet radni sto; slika |
| 6 | `GOODBYE TEST NIGHT` | Isto sa *Laku noć · Good night* |
| 7 | Neo meni › *Laku noć* (gašenje) | Ekran za rastanak dve sekunde, pa se računar gasi; sledeći put pritisni taster dok se vidi: odmah nestaje |
| 8 | `GOODBYE OFF`, ugasi, pokreni ponovo, `GOODBYE ON` | Dok je isključeno, nema ekrana za rastanak |
| 9 | `LIBSTAT`, pa `LIBSTAT neo-gfx` | Tabela biblioteka (neo-rt, neo-gfx, neo-keys, neo-ring), *Deljeno 0 KB*, koliko bi deljenje uštedelo, i one u planu; pa programi koji nose neo-gfx |
| 10 | `PREFS FIND karte`, `PREFS FIND rastanak`, `PREFS FIND biblioteke` | *Zvučne karte*, *Ekrani za rastanak*, *Biblioteke* |

Isto kao spisak: 1) SOUND CARDS (slika); 2) SOUND WHY (slika); 3) levo i desno gde zvuk radi; 4) Neo › Zvučne karte; 5) GOODBYE TEST (slika); 6) GOODBYE TEST NIGHT; 7) gašenje ga pokazuje, taster ga preskače; 8) GOODBYE OFF i ON; 9) LIBSTAT; 10) PREFS FIND nalazi sva tri.

## 4av. Meni za start u Neo izgledu (16. decembar 2026, korak 806)

Pokreni **instalirani** Neo, osvežen novim `neo-update.tar` (Neo meni › *Osveži Neo sa fleša*). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut iz Neo menija za start može da ga traži). Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Uključi računar (Neo prvi) i sačekaj | Meni za start u Neo izgledu: noćnoplav ekran, Dijanin logo, *Neo Boing Platinum OS*, zaobljen panel sa stavkama na engleskom i srpskom, plava traka na prvoj sa crvenom tačkom, ispod panela traka koja se prazni, *Starts in N s · Kreće za N s*; posle 10 s kreće Neo; slika |
| 2 | Restartuj, pritisni dva puta **strelicu dole**, pa jednom **gore** | Plava traka prati; *Count stopped · Odbrojavanje stalo* |
| 3 | Pritisni **K** | Klasičan tekstualni meni iz 4at, na istoj stavci; slika |
| 4 | Restartuj i sačekaj | Opet klasičan meni (izbor je zapamćen) |
| 5 | Pritisni **C** | Opet Neo izgled; **Enter** na prvoj stavci, kreće Neo |
| 6 | U Neu: traka menija › Neo › *Izgled menija za start (Neo / klasičan)* | Neo DOS: *Meni za start: klasičan ...* i *Vidi se pri sledećem startu.* |
| 7 | Traka menija › Neo › *Restartuj računar (kroz BIOS)* | Pojavi se klasičan meni; **C** vraća Neo izgled |
| 8 | U Neo DOS-u: `DUALBOOT MENU` | *Meni za start: Neo izgled ...* |
| 9 | Da li je u Neo izgledu nešto odsečeno ili mutno na 1920 x 1080? | Zapiši uz sliku |

Isto kao spisak: 1) Neo izgled i traka odbrojavanja (slika); 2) strelice pomeraju traku, odbrojavanje staje; 3) K daje klasičan meni (slika); 4) klasičan meni ostaje posle restarta; 5) C vraća Neo izgled; 6) stavka Neo menija menja izgled; 7) sledeći start pokazuje klasičan meni; 8) `DUALBOOT MENU` kaže izgled; 9) ništa odsečeno na 1920 x 1080.

## 4au. Reči za prevod: tvoja odluka (16. decembar 2026, korak 758)

Devet srpskih reči iz [TRANSLATION-REVIEW.sr.md](TRANSLATION-REVIEW.sr.md) koje čekaju tvoju odluku. Ništa nije promenjeno: pogledaj reč u Neo-u i u kolonu Rezultat upiši šta da ostane ili šta da bude. Radi u bilo kom ISO-u od S-165 dalje, sa jezikom `sr`. Traje oko 10 minuta. Prečice su već odlučene (16. decembar 2026): Win+L ostaje za izglede, zaključavanje ekrana je Win+Shift+L.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `RESET` u Neo DOS-u (pitanje sa dugmadima) | Dugme za gašenje kaže *Laku noć*. Odluči: ostaje šaljivo *Laku noć*, ili *Isključi* kao svuda? |
| 2 | Prvi koraci, strana o restartu, pa `ACCESS KEYS` | Shift+Alt+Alt se u obilasku zove *meki reset*, a u ACCESS KEYS *topli restart*. Odluči jedno ime (predlog: *topli restart*) |
| 3 | Neo meni › Prvi koraci, `TOUR` u Neo DOS-u, `PREFS FIND tura` | Isti obilazak se zove *Prvi koraci*, *Obilazak* i *tura*. Odluči jednu reč (predlog: *Prvi koraci* svuda, *tutorijal* samo za pretragu) |
| 4 | `CRASH`, pa pogledaj dugmad prozora Kosača | Dugme kaže *Sačuvaj* (EN *Save report*); *Sačuvaj izveštaj* ne staje u dugme. Odluči: ostaje *Sačuvaj*? |
| 5 | `GFX PROFILE` | Izbor koji nije dostupan piše *sivo*. Odluči: *nedostupno*, ili ostaje *sivo*? |
| 6 | `TOUCH RAM:proba` | Red kaže *Datum osvežen: RAM:proba*. Odluči: u redu, ili *Dodirnuto*? |
| 7 | Klikni Dijanu na stolu | Oblačić kaže *Vau!*. Odluči: ostaje *Vau!*, ili srpski *Av!*? |
| 8 | `INSTALL CHECK` (najlakše sa stika, bez Neo stavke u firmveru) | Red *Neo nije bio u spisku firmvera.* Odluči: ostaje, ili *Neo nije u spisku firmvera.*? |
| 9 | `RESTORE USB0: DO <datum>` (Vremeplov, kao 4aq tačka 12) | Red *Povratna karta: ...*. Odluči: šala ostaje, ili *zapis za vraćanje*? |

Isto kao spisak: 1) Laku noć ili Isključi; 2) meki reset ili topli restart; 3) Prvi koraci, Obilazak, tura ili tutorijal; 4) Sačuvaj na Kosaču; 5) sivo ili nedostupno; 6) Datum osvežen ili Dodirnuto; 7) Vau ili Av; 8) nije bio ili nije u spisku firmvera; 9) Povratna karta ili zapis za vraćanje.

## 4at. Meni za start kao GRUB, i nema više Windows-a u Neo meniju (16. decembar 2026, korak 757)

Pokreni **instalirani** Neo, osvežen novim `neo-update.tar` (Neo meni › *Osveži Neo sa fleša*). **Prvo zapiši BitLocker ključ za oporavak** (Windows pokrenut iz Neo menija za start može da ga traži). Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Uključi računar (Neo prvi) i sačekaj | Meni za start: okvir sa stavkama, prva u obrnutim bojama (svetla traka), *"Neo Boing Platinum OS" starts in 10 s.* odbrojava; posle 10 s Neo se sam pokreće; slika |
| 2 | Restartuj, pritisni jednom **strelicu dole** | Traka prelazi na *Neo, text only*; red kaže *Count stopped: choose with ↑ ↓ and press Enter.* i ništa se ne pokreće samo |
| 3 | Nekoliko puta **gore**, **dole**, **Home**, **End**, pa **Enter** na prvoj stavci | Traka prati tastere (gore sa vrha ide na dno); Enter pokreće stavku pod trakom |
| 4 | Restartuj, pritisni **2** | Odmah se pokreće Neo samo tekst (tasteri sa brojevima i dalje rade) |
| 5 | Restartuj, strelicama i Enterom izaberi *Windows (on this PC's disk)* | Pokreće se Windows (BitLocker jednom može da traži ključ) |
| 6 | Restartuj, izaberi *UEFI firmware settings (BIOS)* | Računar se restartuje pravo u ASRock UEFI podešavanja; izađi sa *Exit without saving* |
| 7 | U Neu: traka menija › Neo | **Nema više** *Restartuj u Windows*; na njenom mestu *Restartuj računar (kroz BIOS)* |
| 8 | Klikni *Restartuj računar (kroz BIOS)* | Neo DOS pokreće `RESTART FULL`: računar ide kroz BIOS (bez toplog skoka u Neo) i staje u meniju za start iz zadatka 1 |

Isto kao spisak: 1) meni za start sa trakom i odbrojavanjem 10 s (slika); 2) strelica dole zaustavlja odbrojavanje; 3) gore, dole, Home, End, Enter; 4) taster 2 i dalje pokreće samo tekst; 5) Windows iz menija; 6) podešavanja firmvera iz menija; 7) nema *Restartuj u Windows* u Neo meniju; 8) *Restartuj računar* ide kroz BIOS do menija za start.

## 4as. Snimanje stanja, tri prsta koja se drže 2 sekunde, Podešavanja, Testerski sto (12. decembar 2026, koraci 697, 698, 699, 691)

Pokreni **instalirani** Neo, prvo osvežen sa `neo-update.tar` (S-165) kroz zadatak 13 (Neo meni › *Osveži Neo sa fleša*). Stanje se piše na Neo particiju (`DH0:state/`). Prvo zapiši BitLocker ključ za oporavak. Traje oko 20 minuta. Ista lista je i u Neo-u: `TESTER TASKS`, a `TESTER PASS <n>` i `TESTER EXPORT` pišu tvoje oznake u Markdown.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Ctrl+Alt+Del pritisni kratko i pusti | Ništa se ne dešava; BOOTLOG salute kaže "let go too soon" |
| 2 | Ctrl+Alt+Del drži 2 do 3 sekunde, pa pusti | "State saved to DH0:state/...", pa topli restart; posle starta "Nastavljaš gde si stao (restart...)" |
| 3 | Shift + levi Alt + desni Alt drži 2 sekunde | Isto kao zadatak 2 |
| 4 | SET probni da, CD RAM:, pa Neo meni › Ponovo pokreni Neo | Posle restarta SET pokazuje probni = da, a prompt je na RAM: |
| 5 | STATE | Automatski snimak na svakih 5 minuta, spisak snimaka u DH0:state/ |
| 6 | STATE AUTO 1, sačekaj 2 minuta, ugasi struju dugmetom, pa upali | "Nastavljaš gde si stao (automatski snimak...)" i "Posle nestanka struje" |
| 7 | Neo meni › Laku noć, pa upali | Čist start: nema reda "Nastavljaš gde si stao" |
| 8 | Levi Shift + desni Shift + Esc | Tvrdi reset odmah, ništa se ne snima (izlaz u nuždi) |
| 9 | Neo meni › Podešavanja | Neo DOS pokazuje PREFS: izgled, zvuk, mreža, jezik, efekti, pristupačnost, start |
| 10 | PREFS ADVANCED, pa PREFS FIND zvuk | Napredna podešavanja sa tvrdim resetom (RESTART FULL) i RAD: kao eksperiment; pretraga nalazi Zvuk |
| 11 | TESTER, TESTER TASKS, TESTER PASS 1, TESTER EXPORT | Lista ovih zadataka; fajl tester-results.md na stiku (USB0:) ili DH0: |
| 12 | TESTER REPORT probna prijava | Fajl neo-bug-report.md sa krajem boot loga |
| 13 | INSTALL UPDATE FLASH (Neo meni › Osveži Neo sa fleša) | Instalirani Neo dobija S-165 bez brisanja tvojih fajlova |

Isto kao spisak: 1) kratko Ctrl+Alt+Del ne radi ništa; 2) Ctrl+Alt+Del držan: stanje sačuvano, topli restart, nastavljaš (slika); 3) Shift+Alt+Alt držan; 4) SET i CD se vraćaju posle Restarta; 5) STATE; 6) nestanak struje: nazad na poslednji snimak (slika); 7) Laku noć: čist start; 8) Shift+Shift+Esc odmah; 9) Neo meni › Podešavanja; 10) PREFS ADVANCED, PREFS FIND; 11) TESTER, EXPORT; 12) TESTER REPORT; 13) INSTALL UPDATE FLASH.

## 4ar. Popravke iz testa S-163 i osvežavanje iz Neo menija (12. decembar 2026)

**Stavka 1 piše na tvoj disk** (samo `\EFI\neo\`). Prvo zapiši BitLocker ključ za oporavak. Traje oko 10 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Kopiraj `neo-update.tar` (S-164) na FAT32 fleš. Pokreni **instalirani** Neo (bez stika za pokretanje), utakni fleš, pa Neo meni › *Osveži Neo sa fleša* | *Update file USB0:neo-update.tar: ... every file matches its SHA-256*, promenjeni fajlovi *updated*, *Neo on nvme is updated*; restart: O sistemu pokazuje novi build; slika |
| 2 | `SETENV look ice`, pa `HELP` (red o izgledima) | **Win+L**, nigde Win+L; nigde *Win taster* / *Win key* |
| 3 | `ACCESS CAPTIONS ON` | `Saved access="... captions" to ENVARC:` (vrednost pod navodnicima) |
| 4 | Izgled *Ja volim Srbiju* | dugmad na Traci ćirilicom: **Нео**, **Нео ДОС**; slika |
| 5 | Instalirani Neo pokrenut sa diska: `SETENV SAVE boja plava` | nema napomene da je DH0: u memoriji |

Isto kao lista: 1) Neo meni › Osveži Neo sa fleša (slika); 2) Win+L u HELP-u; 3) vrednost za access pod navodnicima; 4) Traka ćirilicom na Ja volim Srbiju (slika); 5) bez napomene o memoriji kad je start sa diska.

## 4aq. Osvežavanje u mestu, SATA diskovi, ceo prazan disk, Neo ostaje prvi, verzije podešavanja, Time Traveller, natpisi za zvuk, dugmad prozora (11. decembar 2026, koraci 684 do 688, 277, 278, 361, 362, 159)

**Stavke 1 do 4 pišu na tvoj disk** (samo `\EFI\neo\`, posle instalacije iz 4ap). Pre početka: **zapiši BitLocker ključ za oporavak**. Traje oko 25 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Sa Neom instaliranim iz S-162 (4ap): pokreni **ovaj** ISO (ili Secure Boot sliku) sa stika, `INSTALL CHECK` | fajlovi se *razlikuju od ovog sistema* (instaliran je stariji Neo) |
| 2 | `INSTALL UPDATE NVMe` | po red za svaki fajl *updated*, *Provera: SHA-256 svakog osveženog fajla se slaže*, *Neo on NVMe is updated ... Your files on DH0: and the partitions were not touched*; slika |
| 3 | Izvadi stik, restartuj | pokreće se instalirani Neo, sada ova verzija (`VERSION`, O sistemu); tvoj `DH0:proba.txt` iz 4ap je i dalje tu |
| 4 | Od sada, za svaki novi ISO: ponovo koraci 1 do 3, bez nove instalacije | isto |
| 5 | `HWCHECK` | dva SATA kontrolera (cf:00.0, d0:00.0) su *[OK] SATA (AHCI): Fortress drajver* |
| 6 | `BOOTLOG sata`, pa `MOUNT` | *SATA0: port N, "<model>", ... read only* za svaki SATA disk; njihove particije; slika |
| 7 | `MOUNT USB0 SATA0 1` (particija sa FAT, exFAT ili NTFS), `DIR USB0:` | njeni fajlovi; ništa se ne piše |
| 8 | `DUALBOOT KEEP ON`, restartuj dva puta | *Neo je prvi u spisku firmvera*; Neo se pokreće sam oba puta |
| 9 | `SETENV SAVE boja plava`, `SETENV SAVE boja crvena`, `ENVARC VERSIONS boja`, `ENVARC RESTORE boja 1`, `GETENV boja` | verzija 1 *plava*; zatim se *plava* vraća |
| 10 | `BACKUP USB0:` sa stikom (ili `BACKUP RAM:`) | *Rezervna kopija: USB0:neo-....timetrip (N fajlova, ... KiB)* |
| 11 | `ECHO drugo > DH0:proba.txt`, `RESTORE USB0:` | *menja se proba.txt*; *Ništa nije zapisano. Da vratiš, otkucaj i datum kopije: ... DO GGGG-MM-DD* |
| 12 | `RESTORE USB0: DO <taj datum>`, `TYPE DH0:proba.txt` | *Vraćeno ... Povratna karta: RESTORE DH0:return.timetrip DO ...*; opet stari tekst |
| 13 | `ACCESS CAPTIONS ON`, `SOUND FRULA` | obaveštenje na radnom stolu *Zvuk: frula*, uz sam zvuk |
| 14 | Bilo koji prozor: tri kvadratića gore desno | sleva **smanji, uvećaj, zatvori**; uvećaj širi prozor preko radnog stola (nema crnog ekrana), drugi klik ga vraća; Win+F i dalje pravi poseban ekran |
| 15 | `THEME SHOW` dok je uključen Roots | *uzorak Neo Srebro kao JSON (sada uključen izgled: roots)* |
| 16 | Neo meni, na oba jezika (SR · EN) | svaka stavka cela, nijedna odsečena; *Ponovo pokreni Neo* (brzo, toplo) i *Restart računara* (kroz BIOS) |
| 17 | Neo je prvi od S-162: pokreni Neo (sam se pokreće), `DUALBOOT FIRST WINDOWS`, restart | **Windows se opet sam pokreće**, kao pre Neo-a; Neo sada iz menija firmvera (F11) › *Neo Boing Platinum OS* |
| 18 | Pokreni Neo sa F11 › *Neo Boing Platinum OS* | čist ekran (bez logoa ploče ispod), meni 1 do 4, **odbrojavanje od 10 s** koje se vidi; bilo koji taster ga zaustavlja; Enter pokreće radni sto; 4 pokreće Windows |
| 19 | `SOUND` | ako je zvuk ploče na USB-u (ASRock WRX80 Creator: Realtek ALC1220-VB): *this PC's sound chip is on USB (....:...., USB Audio Class)*; slika. `BOOTLOG usb`: red *USB sound (USB Audio Class, not driven yet: step 689)* |
| 20 | Kopiraj `neo-update.tar` (pored ISO-a) na FAT32 fleš. Pokreni **instalirani** Neo (bez ISO-a), utakni fleš, `MOUNT`, pa `INSTALL UPDATE NVME FROM USB0:neo-update.tar` | *Update file USB0:neo-update.tar: ... every file matches its SHA-256*, pa *already this version* (posle stavke 2) ili fajlovi *updated*; slika. Od sada je ovo dovoljno za svaku novu verziju |

Isto kao spisak: 1) pokreni novi ISO, INSTALL CHECK; 2) INSTALL UPDATE NVMe (slika); 3) restart: nova verzija, fajlovi ostali; 4) svaki novi ISO isto; 5) HWCHECK SATA; 6) BOOTLOG sata, MOUNT (slika); 7) MOUNT USB0 SATA0 1; 8) DUALBOOT KEEP ON; 9) ENVARC VERSIONS i RESTORE; 10) BACKUP; 11) RESTORE pregled; 12) RESTORE DO; 13) ACCESS CAPTIONS; 14) dugmad prozora; 15) THEME SHOW; 16) meniji celi, nova imena za restart; 17) DUALBOOT FIRST WINDOWS: Windows se sam pokreće; 18) F11 › Neo: čist meni, 10 s odbrojavanja; 19) SOUND imenuje USB zvučni čip; 20) INSTALL UPDATE NVME FROM USB0:neo-update.tar iz instaliranog Neo-a.

## 4ap. Instalater piše: Neo na tvom disku pored Windowsa, UEFI stavka, start sa diska, vraćanje (11. decembar 2026, koraci 674 do 683)

**Ova lista piše na tvoj NVMe disk** (samo stavka 6 i dalje, i tek kad otkucaš ime diska). Pre početka: u Windowsu napravi rezervnu kopiju u koju veruješ, a ako je BitLocker uključen (`manage-bde -status` u administratorskom prozoru, ili Podešavanja › Privatnost i bezbednost › Šifrovanje uređaja) **zapiši BitLocker ključ za oporavak** ili pauziraj BitLocker za jedan restart (`manage-bde -protectors -disable C: -RebootCount 3`). Kad se Windows pokreće preko drugog loadera, BitLocker jednom može da traži ključ. Prvo napravi mesto: Windows Upravljanje diskovima › C: › *Smanji volumen* za 64 GB (bar 16 GB). Traje oko 30 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | Pokreni sa stika: ISO sa **isključenim** Secure Boot-om, ili Secure Boot sliku (`...-secureboot.img`) sa **uključenim** Secure Boot-om i upisanim ključem | radni sto kao i uvek |
| 2 | `PART` | traka diska sa slobodnim mestom koje si napravio (*free, from ...*); slikaj |
| 3 | `INSTALL PLAN` | *Napravi "Neo" ... u slobodnom prostoru diska NVMe*, *Kopiraj Neo boot fajlove ... \EFI\neo\*, *Dodaj stavku za pokretanje u UEFI*, *Dodaj Neo u Windows boot meni*; slikaj |
| 4 | `INSTALL DO` (bez imena diska) | *Ništa nije zapisano. Da bi Instalacija ovo uradila, otkucaj ime diska: INSTALL DO NVMe* |
| 5 | `INSTALL CHECK` | *Neo nije instaliran na diskovima ovog računara*, i red za UEFI |
| 6 | `INSTALL DO NVMe` | šest redova sa trakom, 1/6 do 6/6: stare tabele sačuvane, boot fajlovi u \EFI\neo\, Neo particija, *Partition N "Neo" in both copies of the GPT*, *Read back: ... match*, *UEFI entry Boot#### ... first in the order*; pa *Neo je instaliran*; **slikaj molim te**. Bilo koji red *Instalacija nije uradila ništa: ...*: slikaj, ništa nije zapisano |
| 7 | `INSTALL CHECK`, pa `DUALBOOT LIST` (ili Neo › *Instalirani Neo (provera)*, *UEFI spisak za pokretanje*) | Neo particija *a Neo disk*, fajlovi *same as this system*, *neo.cfg: neo.root=...*; spisak firmvera sa *Neo Boing Platinum OS* na mestu 1 i *Windows Boot Manager* ispod; slikaj |
| 8 | Izvadi stik, restartuj | firmver pokreće **Neo sa diska**: *Neo loader: starting the installed Neo*, meni 1 do 4 (4 = Windows) 3 sekunde, pa radni sto; javi ako firmver ode pravo u Windows |
| 9 | `BOOTLOG partition`, `INSTALL CHECK` | *DH0: is the Neo partition (partition N of the NVMe disk, ... MiB)*; *DH0: is on it now* |
| 10 | `ECHO zdravo > DH0:proba.txt`, restart, `TYPE DH0:proba.txt` | *zdravo*: Neo sad čuva tvoje fajlove na svojoj particiji |
| 11 | Restart; u meniju loadera pritisni **4** | pokreće se Windows (BitLocker jednom može da traži ključ, vidi gore) |
| 12 | U Windowsu kao administrator: `mountvol S: /S`, pa `S:\EFI\neo\neo-dual-boot.cmd` | Secure Boot isključen: *Neo is in the Windows boot menu*; uključen: *Neo is in the firmware boot list*. **Još nije provereno na Windowsu 10 ni 11: slikaj svaki red molim te.** `neo-dual-boot.cmd remove` vraća |
| 13 | Nazad u Neu: `DUALBOOT WINDOWS` u Neo DOS-u (od koraka 757 više nije u Neo meniju; Windows je stavka menija za start) | *Sledeći start jednom: Windows*; računar jednom startuje Windows, pa je Neo opet prvi |
| 14 | `DUALBOOT FIRST WINDOWS`, restart; pa sa stika ili F11 `DUALBOOT FIRST NEO` | Windows se pokreće sam; pa opet Neo (Windows prvi ako BitLocker stalno traži ključ) |
| 15 | `INSTALL UNDO NVMe` iz instaliranog Nea | *Instalacija nije uradila ništa: Neo is running from this partition now ...* (Neo ne briše sebe dok radi sa te particije; pokreni sa stika) |
| 16 | Samo ako želiš da Neo ode: pokreni sa stika, `INSTALL UNDO NVMe`, pa `PART` | *\EFI\neo\ removed*, *Partition N "Neo" ... removed from both tables*, *UEFI entry ... removed*; PART opet pokazuje slobodno mesto; Windows se pokreće kao ranije |

Isto kao lista: 1) start sa stika; 2) PART (slika); 3) INSTALL PLAN (slika); 4) INSTALL DO bez imena; 5) INSTALL CHECK; 6) INSTALL DO NVMe (slika); 7) INSTALL CHECK, DUALBOOT LIST (slika); 8) restart bez stika: Neo sa diska; 9) BOOTLOG partition, INSTALL CHECK; 10) fajl na DH0: preživi restart; 11) meni loadera 4 pokreće Windows; 12) neo-dual-boot.cmd u Windowsu (slika svakog reda); 13) DUALBOOT WINDOWS; 14) DUALBOOT FIRST WINDOWS i NEO; 15) INSTALL UNDO odbija sa diska; 16) po želji: INSTALL UNDO sa stika.

## 4ao. Ovaj računar, drajveri, particije, plan instalacije, dual boot sa Windowsom i Linuxom, pristupačnost (11. decembar 2026, koraci 229 do 232, 673, 150 do 154)

Stik ne treba (pomaže za stavke 9 i 10). **Ništa sa ove liste ne piše na tvoj NVMe disk**: PART, INSTALL PLAN i DUALBOOT samo čitaju. Traje oko 15 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `HWCHECK` (ili traka menija › Neo › *Ovaj računar*) | svaki PCI uređaj sa *[OK]*, *[??]* ili *[NE]*: Arc B580 *[??]* (ekran od boot loadera), NVMe *[OK]*, USB *[OK]*, Intel LAN *[OK]*, SATA *[??]*; poslednji red ih broji; **slikaj molim te** |
| 2 | `DRIVERS`, pa `DRIVERS SAVE` | za svaki *[??]*: šta mu treba, *osnova*, *licenca*, *izvor*, *veličina*; ništa se ne preuzima; *Spisak je u dh0:neo-hardware.txt* |
| 3 | `PART` (ili Neo › *Particije*) | tvoj NVMe disk kao traka (E EFI, M MSR, W Windows, R oporavak, . slobodno) i red za svaku particiju sa veličinom; slobodan prostor, ako ga ima; **slikaj molim te** |
| 4 | `INSTALL PLAN` | ili plan sa brojevima (*Napravi "Neo" ... u slobodnom prostoru*, *Kopiraj Neo boot fajlove ... \EFI\neo\*, *Dodaj stavku za pokretanje u UEFI*, *Dodaj Neo u Windows boot meni*, *Windows ostaje kakav jeste*) ili, bez slobodnog mesta, *Neo nikad ne smanjuje Windows particiju sam* i kako se C: smanjuje u Windowsu; slikaj |
| 5 | `INSTALL PLAN WHOLE`, pa `INSTALL DO` | traži ime diska; *INSTALL DO* kaže da Instaler još ne piše (`INSTALL PLAN WHOLE NVMe` samo ispiše plan, ništa se ne dešava, ali ga čitaj mirno) |
| 6 | `DUALBOOT` (ili Neo › *Windows i Linux pored Nea*) | *NVMe partition EFI 1: Windows Boot Manager*, Linux ako ga nađe, pa tri načina da se Neo pokrene bez F11; slikaj |
| 7 | Restart; u GRUB meniju (1 sekunda, strelica ga zaustavlja) | nove stavke dole: **Windows (on this PC's disk)** i **UEFI firmware settings (BIOS)**; izaberi *Windows*: Windows 11 se pokreće, bez F11; javi ako ne |
| 8 | Nazad u Neu: `DUALBOOT SCRIPT` | *Windows skripta je u dh0:neo-dual-boot.cmd* (ili USB0: sa stikom); `TYPE` da je pročitaš. **Ne pokreći je još u Windowsu**: treba joj Neo instaliran na disk (deo koraka 231 koji piše) |
| 9 | Po želji: sa FAT32 stikom, `DUALBOOT SCRIPT` | skripta ide na `USB0:neo-dual-boot.cmd`, da je kasnije poneseš u Windows |
| 10 | Po želji, Secure Boot stik (`...-secureboot.img`, Secure Boot uključen, ključ upisan): stavke 1, 3 i 6 | isti odgovori; `SECUREBOOT` sve *yes* |
| 11 | `ACCESS CONTRAST ON` | ceo radni sto crno-belo sa tamnoplavom, debele ivice; slikaj; `ACCESS CONTRAST OFF` vraća tvoj izgled |
| 12 | `ACCESS POINTER 3`, pa `ACCESS POINTER 2` | strelica tri, pa dva puta veća; i dalje pokazuje gde je pokazivala |
| 13 | `ACCESS FOCUS ON`, pa nekoliko puta Win+Tab | debeo okvir oko prozora napred, ide sa Win+Tab |
| 14 | `ACCESS STICKY ON`; pritisni i pusti **Shift**, pa **a**; pa **Win** (pusti), pa **L** | veliko *A*; dolazi sledeći izgled (Win+L jednim prstom); `ACCESS STICKY OFF` gasi |
| 15 | `ACCESS`, `ACCESS KEYS`, `ACCESS MOTION OFF` | pet podešavanja i stanje; spisak za samo tastaturu; efekti stoje (smanjeno kretanje) |
| 16 | Restart (topli), pa `ACCESS` | sve kako si ostavio (čuva se u `ENVARC:access`) |

Isto kao lista: 1) HWCHECK (slika); 2) DRIVERS, DRIVERS SAVE; 3) PART (slika); 4) INSTALL PLAN (slika); 5) INSTALL PLAN WHOLE, INSTALL DO; 6) DUALBOOT (slika); 7) GRUB: stavka Windows pokreće Windows; 8) DUALBOOT SCRIPT, TYPE (ne pokreći još); 9) stik po želji; 10) Secure Boot stik po želji; 11) ACCESS CONTRAST ON/OFF (slika); 12) pokazivač 3x, 2x; 13) okvir fokusa sa Win+Tab; 14) lepljivi tasteri Shift pa a, Win pa L; 15) ACCESS, KEYS, MOTION OFF; 16) restart čuva.

## 4an. AmigaOS raspored, start skripte, Secure Boot lanac, zadaci, Domar, temperatura, Fioka, ikona na stolu, Dolaziš sa (11. decembar 2026, koraci 655 do 657, 206 do 209, 226, 228, 368)

Stik ne treba, osim za stavku 14 (Secure Boot stik, po želji).

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `ASSIGN` | diskovi, pa *SYS:, C:, S:, L:, LIBS:, DEVS:, PREFS:, TOOLS:, EXPANSION:, TEMP:, T:* svaki sa svojim mestom, kao na Amigi; slika |
| 2 | `DIR C:`, pa `TYPE S:startup-sequence`, pa `TYPE LIBS:README` | programi; sistemska start skripta (komentari); šta će biti u LIBS: |
| 3 | `STARTUP` | *1 BOOT:s/startup-sequence ran*, pa tvoje DH0: skripte (*not there* ako ih nisi pravio) |
| 4 | `SECUREBOOT` | *Secure Boot: not used (started by GRUB, the normal stick)* i pet karika, samo karika 5 *yes* |
| 5 | `SENSORS` | **temperatura Threadrippera** (*AMD Zen Tctl (SMN)*) i po red za svaki CCD; **slika molim**: ako piše *No temperature sensor*, javi |
| 6 | Pogledaj Bar, levo od dugmeta za jezik | stepeni (npr. *45°C*), crno dok je hladno, narandžasto kad je vruće; klikni | Domar se otvara na *Temperatura*: veliki broj, granica, stubići poslednjeg sata (jedan u minutu: ostavi 10 minuta pa pogledaj opet) |
| 7 | Traka menija › Neo › *Domar* | kartica *Zadaci*: prvo tvoji programi, pa *system*, pa *kernel*, sa CPU sekundama i udelom; slika |
| 8 | `RUN hello-window &`, pa u Domaru klik na *Stani* kod hello-window, pa *Dalje*, pa *X* | Neo DOS dobija `PAUSE n`, `RESUME n`, `BREAK n`; prozor prestane da odgovara, opet odgovara, pa se zatvori (*ended by BREAK* u `BOOTLOG`) |
| 9 | Klik na *?* pored *display* | Dijana kaže zašto radi (*Crta radni sto, prozore, Bar i mene*) |
| 10 | `TASKS`, pa `BREAK 5` | tabela sa *CPU s* i *Share*; BREAK na neodos kaže *keeps the system going; it is left alone* |
| 11 | `DRAWER BOOT:`, pa `GRAB` i `DRAWER RAM:t/` | prozor *Drawer* sa ikonama: programi, strane teksta sa redovima, skripta; snimak ekrana kao sopstvena mala slika; slika |
| 12 | `RUN hello-window &`, pa traka menija › Prozor › *Ikona na radnom stolu* (ili `ICONIFY`) | prozor postane svoja mala slika gore levo na radnom stolu; dupli klik ga vraća |
| 13 | `KEYS FROM AMIGA` (i WINDOWS, MAC, LINUX, QL, CONSOLE, RARE); Pomoć › Prvi koraci, poslednja strana | tabela tastera; sedam dugmadi na poslednjoj strani (QL/8-bit, Konzola, Retko su nova) |
| 14 | Po želji, sa Secure Boot stikom (`neo-boing-platinum-os-x86_64-secureboot.img`, Secure Boot uključen, ključ upisan): `SECUREBOOT` | *Secure Boot: on; shim, loader, Fortress and BOOT: all checked.*, karike 1 do 5 *yes* |

Isto kao spisak: 1) ASSIGN; 2) DIR C:, TYPE S:, LIBS:; 3) STARTUP; 4) SECUREBOOT; 5) SENSORS (slika); 6) stepeni na Baru i grafik sata; 7) Neo › Domar; 8) Stani, Dalje, X; 9) dugme ?; 10) TASKS, BREAK 5; 11) DRAWER (slika); 12) ikona na stolu; 13) KEYS FROM i sedam dugmadi; 14) po želji Secure Boot stik.

## 4am. Neo Kit gadžeti, tema iz fajla, ikone, sličice, mod ekrana, obaveštenja, Pomoć za ceo sistem, Dolaziš sa (11. decembar 2026, koraci 223, 224, 225, 302, 333 do 336, 227, 366, 367)

Stik nije potreban (pomaže za stavku 6). Traje oko 15 minuta.

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `GFX MODE` | *Xe pipe A: 1920 x 1080, total ..., measured 59.9x Hz* (ili osvežavanje tvog monitora), pa *Target: 1920 x 1080 at N Hz*; **fotografija molim**: izmereno osvežavanje i ukupne vrednosti su ono što sledeći deo programira |
| 2 | `GFX EDID`, pa ponovo `GFX MODE` | cilj sada navodi monitorov sopstveni tajming (EDID) i najbrže osvežavanje na 1920 x 1080; fotografija |
| 3 | `KIT GADGETS` | četiri reda i *GADGETS: all good.* |
| 4 | Pomoć › *Neo Kit (lista, gadžeti, ikone)*, kartica *Gadžeti* | traka alata, traka napretka koja se puni iznova, blok koji šeta, pita i četiri stubića, u bojama izgleda; fotografija |
| 5 | Kartica *Ikone* | osam ikona u četiri veličine, prva sa mekim sjajem, i crni red u visokom kontrastu; fotografija |
| 6 | `GRAB`, pa `THUMB TEMP:` + ime fajla koje je `GRAB` dao, dva puta | *3840 x 2160* ili *1920 x 1080 -> 96 x 54 in N ms*, drugi put *from the cache*; fotografija (vreme pokazuje brzinu Threadripper-a) |
| 7 | `THEME TEST`, pa `THEME SAVE RAM:t.json`, pa `TYPE RAM:t.json` | *THEME: all good.* i tema Neo Srebro kao JSON |
| 8 | `EDIT RAM:t.json`: promeni `"accent"` u `"#C8A020"`, sačuvaj; `THEME LOAD RAM:t.json` | ceo radni sto odmah dobija novi akcenat (dugmad naslova, Traka, Kit), ništa se ne restartuje; fotografija |
| 9 | `NOTIFY DONE Proba` i `NOTIFY WARN Pazi` | okvir gore desno ispod trake menija 5 sekundi (zelena linija, pa narandžasta); klik ga sklanja |
| 10 | Traka menija › Neo › *Obaveštenja* | spisak poslednjih, najnovije prvo |
| 11 | Pomoć › *Pomoć za ceo sistem* | deset tema, svaka sa *Uradi*, *Gledaj*, *Otvori*; klik na ime teme: dva reda za čitanje; klik na *Uradi* kod *Diskovi i stikovi*: Neo DOS pušta `MOUNT`; fotografija |
| 12 | `HELP DISKS`, `HELP LOOKS WATCH` | tekst teme i njena tri puta; obilazak se otvara na strani Izgled |
| 13 | `TOUR`, pa *Dalje* do poslednje strane | *Dolaziš sa...* sa Windows, Mac, Amiga, Linux; klik na jedan: tri saveta; Neo DOS ga pamti (`GETENV from`); fotografija |
| 14 | `TOUR FROM WINDOWS` u Neo DOS-u | četiri reda za korisnike Windows-a |

Isto kao spisak: 1) GFX MODE (fotografija); 2) GFX EDID, pa GFX MODE (fotografija); 3) KIT GADGETS; 4) kartica Gadžeti (fotografija); 5) kartica Ikone (fotografija); 6) GRAB i dva puta THUMB (fotografija); 7) THEME TEST, SAVE, TYPE; 8) THEME LOAD sa novim akcentom (fotografija); 9) NOTIFY DONE i WARN; 10) Neo › Obaveštenja; 11) Pomoć za ceo sistem (fotografija); 12) HELP DISKS i HELP LOOKS WATCH; 13) strana Dolaziš sa u obilasku (fotografija); 14) TOUR FROM WINDOWS.

## 4al. Brzina diskova, NUMA, NVMe imenski prostori, provera sistema i Kosač (11. decembar 2026, koraci 303, 300, 301, 299, 342, 490 do 494)

Stik ne treba. Pre početka, u Windows-u ili BIOS-u pogledaj da li ploča ima *NUMA nodes per socket* (NPS) i zapiši na čemu je (NPS1 je uobičajeno).

| # | Probaj | Očekuj |
| --- | --- | --- |
| 1 | `BOOTLOG` (pri vrhu) | *System volume: 11 files whole (SHA-256), read only.* i *NUMA: one memory node.* (ili *N memory nodes* sa NPS2/NPS4) |
| 2 | `SYSCHECK` | *SYSCHECK: the system is whole: 11 files on BOOT: match their SHA-256 sums.* |
| 3 | `IOSTAT` | red *NVMe* (i *memory disk*) sa čitanjima, bajtovima i MB/s, red putanje, *NVMe queues: N (one per processor)*, po jedan red za svaki NVMe imenski prostor; **slika molim** (brzina tvog NVMe-a) |
| 4 | `COPY DH1:<neki tvoj veliki fajl, 10 do 60 MB> RAM:`, pa ponovo `IOSTAT` | red NVMe raste; MB/s je prava brzina čitanja tvog diska kroz Neo; slika |
| 5 | `IOSTAT BATCH` | *IOSTAT BATCH: N files of BOOT: ... 2 calls instead of ...*, a u `IOSTAT`-u red *I/O batches (step 299)* |
| 6 | `MEM NUMA` | *One memory node ...* ili čvorovi sa MiB i procesorima; slika |
| 7 | `MOUNT` | ako tvoj NVMe disk ima više imenskih prostora (retko kod kuće), svaki se vidi kao `NVME2` ... samo za čitanje; inače ništa novo |
| 8 | `CRASH` (program koji namerno greši) | Neo DOS pokaže okvir Kosača, a **na radnom stolu se otvori prozor Kosača**: program, *page fault*, Guru Meditation broj, dugmad *Nastavi*, *Ponovo*, *Detalji*, *Sačuvaj*; mirne boje, bez crvenog; slika |
| 9 | Klikni *Detalji* | registri (rax ... rflags) i *trace* |
| 10 | Klikni *Sačuvaj* | Neo DOS kuca `GURU SAVE`: *Saved to RAM:guru-report.txt*; sa stikom, `COPY RAM:guru-report.txt USB0:` |
| 11 | Klikni *Ponovo*, pa *Nastavi* | program se pokreće ponovo (i opet se zaustavi); *Nastavi* zatvara prozor |
| 12 | `GURU STYLE CLASSIC`, pa `CRASH` | okvir u Neo DOS-u je od zvezdica, prozor na stolu ima crveni okvir (ne sa Efekti › Isključeno); `GURU STYLE CALM` vraća mirno |
| 13 | Traka menija › Neo › *Brzina diskova* i › *Provera sistema*; Pomoć › *Poslednji pad (GURU)* | Neo DOS dolazi napred i pokreće `IOSTAT`, `SYSCHECK`, `GURU` |
| 14 | Samo sa Neo diskom u koji se piše (ne samo sa ISO-a): `CRASH`, pa `RESTART` | posle restarta Neo DOS jednom kaže *Last time the system stopped a program: crash, Guru Meditation #0000000E....* (na srpskom *Prošli put je sistem zaustavio program ...*) |

Isto kao lista: 1) BOOTLOG redovi sistema i NUMA; 2) SYSCHECK; 3) IOSTAT (slika); 4) veliki fajl sa DH1:, pa IOSTAT (slika); 5) IOSTAT BATCH; 6) MEM NUMA (slika); 7) MOUNT i imenski prostori; 8) CRASH i prozor Kosača (slika); 9) Detalji; 10) Sačuvaj; 11) Ponovo i Nastavi; 12) GURU STYLE CLASSIC; 13) tri stavke menija; 14) poslednji Guru posle restarta (samo Neo disk).

## 5. Javi nam

Otvori issue sa šablonom **Real PC report** (može i na srpskom). Dodaj:

- model računara ili matične ploče, procesor, BIOS ili UEFI;
- dokle je stiglo: GRUB meni, crn ekran, radna površina, kucanje; **za crn ekran, slika ekrana posle izbora stavke text only** (poslednji redovi kažu gde je podizanje stalo; ako i tu ostane crno, napiši to);
- fotografije `BOOTLOG`-a, `USB`-a i `PCI`-a;
- šta nije radilo: tastatura, miš, neki port, gašenje.

Svaki izveštaj, i „crn ekran posle GRUB-a", pomaže: kaže gde treba tražiti.

## Poznata ograničenja

- Još nema drajvera za mrežu, zvuk, diskove ni Wi-Fi; ništa se ne čuva.
- Niti i programi i dalje rade na prvom jezgru; ostala jezgra rade poslove jezgra (korak 124). Prebacivanje niti na sva jezgra je sledeći korak.
- Na Intel Arc B580 se crta preko frejmbafera koji je podesio firmver (UEFI GOP), sada write-combining. Njen 2D mehanizam, smena slika bez cepanja i druge rezolucije traže pravi Xe drajver, što je veliki kasniji korak (ili Linux domen drajvera na Genode-u).
- Ekran mora biti 800 x 600 sa 32 bita; GRUB to traži od firmvera. Ako firmver ne može, radna površina se ne pojavi (stavka za samoproveru to kaže).
