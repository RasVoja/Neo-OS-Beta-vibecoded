# System 7 uzori: izgled prozora, fontovi i emulator Classic Mac-a u Arkadi

[English](SYSTEM7-REFERENCE.md) · **Srpski** · Plan, 27. novembar 2026.

Vlasnik je tražio da se tri stvari preuzmu iz projekta Kelsidavis/System7. Ovde je šta se pokazalo da taj projekat jeste i šta Neo radi sa svakom tačkom.

## Šta je Kelsidavis/System7

Reimplementacija Apple Macintosh System 7 otvorenog koda za moderan x86 hardver, pisana u C-u, podiže se preko GRUB2 i Multiboot2, pod MIT licencom (prema javnoj statistici repozitorijuma). Sam sebe opisuje kao eksperimentalni dokaz koncepta, napravljen uz pomoć jezičkog modela. **Nije CSS projekat.**

Dve opreznosti: prikazuje font Chicago i dugin Apple logo, koji pripadaju Apple-u. Neo ne kopira ni jedno ni drugo. Neo uzima ponašanje i duh, kako piše specifikacija, nikad Apple-ovu grafiku, fontove ni zaštitne znake.

## 1. CSS za klasične prozore (naslovne trake, radio dugmad, polja za izbor, klizači)

CSS biblioteke za ovaj izgled su zasebni projekti (na primer system7.css). Njihove licence i licence fontova koje isporučuju nisu potvrđene, pa se **ne kopira ni kod ni font**. Umesto toga `docs/assets/first-desk.css` je napisan ispočetka za temu Prvi Sto: prugasta naslovna traka, polja za zatvaranje i zum, jednobitna radio dugmad i polja za izbor, zaobljeni tasteri sa dvostrukim okvirom za podrazumevani, i jednobitni klizači. `first-desk-demo.html` ih prikazuje. Služi za dokumente, demoe i veb stranicu; pravi sistem crta temu u Neo Kitu.

*Još nije pogledano u pregledaču; proveriti pre upotrebe.*

## 2. Stil fonta i ikona za dokumentaciju i demoe

Neo ima sopstveni bitmap font **„Neo System”**, na srpskoj latinici, ćirilici i engleskom, i sopstvene pikselske ikone. **Verzija 0.1 je kodirana (25. decembar 2026, korak 1397):** font 8x16 napravljen iz DejaVu Sans Bold skriptom `scripts/make-neo-system-font.py` (debeli potezi, gusto razmaknuto), koji sto crta u izgledu Prvi sto. DejaVu je pod licencom Bitstream Vera, koja dozvoljava izmenjene verzije ako ne nose imena Bitstream, Vera ili DejaVu, pa se ovaj zove Neo System i ide uz OS. Chicago i Geneva pripadaju Apple-u; Neo ih ne koristi.

### Provera licenci fontova (25. decembar 2026)

Vlasnik je pitao: *„Proveri licencu svakog fonta, ako možemo i da ih damo uz OS.”* Ovo su slobodne rekreacije klasičnih Mac fontova koje koriste projekti poput system.css, i fontovi koje Neo već ima.

| Font | Šta rekreira | Autor | Licenca | Uz Neo? |
| --- | --- | --- | --- | --- |
| **DejaVu Sans, Sans Mono** (osnova Neo System-a i svakodnevnog fonta stola) | ništa, Neo sopstvena osnova | Bitstream, DejaVu tim | licenca Bitstream Vera, DejaVu izmene u javnom domenu | **Da**, već je u OS-u; izmenjene verzije pod drugim imenom |
| **Sysfont** | Chicago (skalabilna obnova) | Arne Ekberg | SIL OFL 1.1 ([README](https://raw.githubusercontent.com/arnesava/sysfont/main/README.md)) | **Da, pravno**: OFL dozvoljava isporuku i izmene; tekst OFL-a ide uz font, izmenjena verzija traži drugo ime. Srpska slova nisu potvrđena (autor kaže da su akcenti nagađani); liči na Chicago, pa samo kao dodatni font u `FONTS:`, ne kao sistemski |
| **ChiKareGo2** | Chicago 12 | Giles Booth | Creative Commons Attribution ([BitFontMaker2](https://www.pentacom.jp/pentacom/bitfontmaker2/gallery/?id=3780)) | **Da, uz navođenje autora** (ime i licenca u O programu i beleškama `FONTS:`); samo latinica |
| **FindersKeepers** | Geneva 9 | Giles Booth | nije potvrđena (licenca nije nađena) | **Ne**, dok autor ne potvrdi licencu |
| **ChicagoFLF** | Chicago | Casady & Greene (Robin Casady) | protivrečno: često se navodi kao javni domen, ali FontSpace ga vodi kao besplatan samo za nekomercijalnu upotrebu | **Ne**, nejasno |
| **Monaco** (kako ga nosi system.css) | Monaco | Apple | Apple-ov font, nema dozvole za isporuku | **Ne** |
| **Urban Renewal** (Athene, Liverpool, Los Altos, Sanfrisco, Valencia, Torrance, Parc Place) | Athens, London, Los Angeles, San Francisco, Venice, Toronto | Kreative Software | nije navedena na stranici | **Ne**, dok se licenca ne potvrdi |
| **system.css** sam (CSS, ne njegovi fontovi) | kontrole System 6 | sakofchit | MIT | **Da** za ideje i kod uz MIT napomenu; svaki njegov font prati svoj red iznad |

**Odluka za 1.0:** sistemski font Prvog stola je naš Neo System (1397). Vlasnik je rekao „da” 25. decembra 2026, pa su Sysfont (OFL) i ChiKareGo2 (CC BY) u `FONTS:` (korak 1398) sa licencom i navođenjem autora; ništa označeno sa *Ne* ne ide uz OS. Nijedan font u Neo-u se ne zove Chicago, Geneva ni Monaco. Obe licence dozvoljavaju naše verzije sa srpskim slovima (OFL pod novim imenom, CC BY uz navođenje autora): korak 1406, *Neo Klasik*.

### Ostali fontovi u `FONTS:` (korak 1398, 25. decembar 2026)

Vlasnik: *„Ubaci odmah još desetak slobodnih a popularnih fontova koji imaju SR podršku, kao i Carlito i Caladea.”* Provereno alatom fontTools za svako srpsko slovo (latinica č ć đ š ž, cela srpska ćirilica); „srpski oblici” znači da font ima svoje oblike za srpski jezik (SRB), na primer srpska kurzivna б, г, д, п, т.

| Font | Licenca | Srpska latinica i ćirilica | Srpski oblici | Spakovano |
| --- | --- | --- | --- | --- |
| Noto Sans | SIL OFL 1.1 | da | da | 252 KiB |
| Noto Serif | SIL OFL 1.1 | da | da | 272 KiB |
| Open Sans | Apache 2.0 | da | ne | 111 KiB |
| Roboto | Apache 2.0 | da | ne | 177 KiB |
| PT Sans | ParaType Free Font License | da | ne | 217 KiB |
| PT Serif | ParaType Free Font License | da | ne | 162 KiB |
| IBM Plex Sans | SIL OFL 1.1 | da | ne | 81 KiB |
| Inter | SIL OFL 1.1 | da | ne | 220 KiB |
| Fira Code | SIL OFL 1.1 | da | ne | 137 KiB |
| JetBrains Mono | SIL OFL 1.1 | da | ne | 119 KiB |
| **Carlito** (metrički jednak Calibri-ju) | SIL OFL 1.1, rezervisano ime „Carlito” | da | da | 261 KiB |
| **Caladea** (metrički jednak Cambria-i) | Apache 2.0 | samo latinica, **bez ćirilice** | ne | 39 KiB |

Svi idu neizmenjeni (na BOOT: samo spakovani sirovim deflate-om); `BOOT:fonts/LICENCES.txt` ima svaki red o autorskim pravima i pune tekstove OFL i Apache licenci. BOOT: raste za oko 2 MiB, pa njegova Neo Zen granica ide sa 2 560 na 4 608 KiB. Za crtanje ovih fontova na stolu treba crtač kontura iz koraka 631, koji sada ima prioritet.

## 3. Emulator Classic Mac-a u Arkadi

Arkada bira način pokretanja programa, a korisnik bira program. Classic Mac OS tu postaje još jedan sistem, na način na koji se danas pokreće Amiga.

| Emulator | Licenca | Pokreće |
| --- | --- | --- |
| Basilisk II | GPLv2 | 68k Mac-ove, System 7 do 8.1 |
| SheepShaver | GPLv2 | PowerPC Mac OS 7.5.2 do 9 |
| Mini vMac (i kao libretro jezgro) | GPLv2 | kompaktne Mac-ove, System 3 do 7.5 |
| Snow | MIT | 68k Mac-ove (128K do Mac II) |
| Advanced Mac Substitute | proveriti | stare Mac programe bez Apple ROM-a i sistemskog softvera |

**Ne isporučuje se:** Apple ROM slike i Apple sistemski softver. Većini ovih emulatora trebaju oba. Arkada traži od korisnika njegove kopije i pokazuje običan opis, a zatim pokreće program kao i za svaki drugi sistem. Emulatori idu kao posebni programi, po pravilu o licencama iz [AMIGA.sr.md](AMIGA.sr.md).

## Provera licence (25. decembar 2026, korak 1014)

Vlasnik je tražio (25. decembar 2026): *„Proveri licencu i stavi u naredni korak za kodiranje.”*

| Pitanje | Odgovor |
| --- | --- |
| Licenca | **MIT**, iz fajla LICENSE u repozitorijumu: *Copyright (c) 2025 Kelsi Rae Davis* (pročitano 25. decembra 2026) |
| Sme li Neo da ga koristi? | Da, MIT kod sme u GPLv3 kod ako se sačuvaju red o autorskom pravu i MIT tekst (u THIRD_PARTY_NOTICES) |
| Šta nas koči | README ga opisuje kao reverzni inženjering Apple System 7 uz pomoć veštačke inteligencije, a slike pokazuju Apple font Chicago i logo. Licenca pokriva autorov rad, ne ono što je uzeto od Apple-a |
| Zato | Korak 1014 proverava svaki fajl koji bismo hteli, jedan po jedan: bez Apple ROM-a ili sistemskog koda, bez Apple fontova, ikona, zvukova i resursa. Koriste se samo fajlovi koji prođu, uz MIT napomenu. Do tada se ništa ne kopira; proučava se ponašanje, kao i do sada |
| Šta bi moglo da koristi | njegov 68K interpreter za Arkadu, spisak Toolbox poziva kao uzor za ponašanje, ispravke pokretanja koje opisuje (GDT, PIC kaskada, UEFI ISO) kao spisak za proveru našeg loadera |

## Redosled

CSS i demo su gotovi odmah. Emulatori dolaze uz Arkadu, posle Linux boxa; Advanced Mac Substitute vredi prvo probati jer ne traži Apple fajlove.
