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

Neo ima sopstveni bitmap font **„Neo System”**, na srpskoj latinici, ćirilici i engleskom, i sopstvene pikselske ikone. **Verzija 0.1 je kodirana (25. decembar 2026, korak 1395):** font 8x16 napravljen iz DejaVu Sans Bold skriptom `scripts/make-neo-system-font.py` (debeli potezi, gusto razmaknuto), koji sto crta u izgledu Prvi sto. DejaVu je pod licencom Bitstream Vera, koja dozvoljava izmenjene verzije ako ne nose imena Bitstream, Vera ili DejaVu, pa se ovaj zove Neo System i ide uz OS. Chicago i Geneva pripadaju Apple-u; Neo ih ne koristi.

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

**Odluka za 1.0:** sistemski font Prvog stola je naš Neo System (1395). Sysfont (OFL) i ChiKareGo2 (CC BY) mogu u `FONTS:` kao dodatni fontovi, sa fajlom licence i navođenjem autora, kad vlasnik kaže; ništa označeno sa *Ne* ne ide uz OS. Nijedan font u Neo-u se ne zove Chicago, Geneva ni Monaco.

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

## Redosled

CSS i demo su gotovi odmah. Emulatori dolaze uz Arkadu, posle Linux boxa; Advanced Mac Substitute vredi prvo probati jer ne traži Apple fajlove.
