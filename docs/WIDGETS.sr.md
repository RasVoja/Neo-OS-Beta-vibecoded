# Vidžet režim: svaki program ima malo lice

[English](WIDGETS.md) · **Srpski** · Plan, 29. novembar 2026.

**Odluka vlasnika projekta, 29. novembar 2026:** ne samo ikonifikacija. Svaki izvorni Neo program, i svaki podržani program u Linux kutiji koji to može, ima **vidžet oblik**. Kad ga umanjiš, ne nestaje kao ikonica: postaje mali živi vidžet na stolu na koji možeš da klikneš i da ga koristiš. Muzički plejer je prvi i uzorni primer: umanjen, to je mali plejer na stolu, kao muzički vidžet na početnom ekranu telefona.

**Obim: [lite].** Vidžet režimu treba samo Neo sto i Neo Kit; radi na običnim x86_64 i ARM računarima (Raspberry Pi 5, Zen 2 ili Intel 10. generacije). Bez Neo hardvera.

## Kako se uklapa u ono što je već planirano

- **Pločica** (vidi deo 8i specifikacije i [FEATURES.sr.md](FEATURES.sr.md)) već ima tri lica: malo, veliko i prozor. Vidžet režim to okreće: i **program** dobija malo i veliko lice, pa su program i njegova pločica jedna stvar, ne dve. Specifikacija pločicu napravljenu od programa zove *replikant*; vidžet režim od toga pravi uobičajen put, ne poseban.
- **Ikonifikacija na sto** (K6 u [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), korak 228) ostaje za programe bez vidžet lica i kao izbor: Alt-klik na dugme za umanjenje daje ikonicu, običan klik vidžet.
- Po pravilu *prvo proširi program, pa dodaj novi* ([MORE-IN-EACH.sr.md](MORE-IN-EACH.sr.md)) **nema posebnog programa za vidžete**: muzički vidžet je Gramofon, vidžet za vreme je pločica Vreme, vidžet za tajmer je Sat.
- Vidžeti stoje na stolu ili na **sloju vidžeta** (jedinstvena mogućnost 1 u [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md)); prevučeš ih gde hoćeš, pamte svoje mesto po monitoru ([MULTI-MONITOR.sr.md](MULTI-MONITOR.sr.md)).

## W1: vidžet režim za programe

- **Umanjenje znači vidžet** za program koji ima vidžet lice; dugme na Traci ostaje, pa se program i dalje nalazi tamo. Jedno podešavanje po programu: *Umanji u: vidžet / ikonicu / samo na Traku*.
- **Malo i veliko lice:** malo je jedan red (na primer tajmer, brzina preuzimanja, ime pesme); veliko je kartica sa najkorišćenijim kontrolama. Dupli klik ili ugao vidžeta vraća ceo prozor, tamo gde je bio.
- **Može da se klikne i živ je:** dugmad, klizač i polje za tekst rade u samom vidžetu; program nastavlja da radi, ništa se ne pokreće ispočetka.
- **Program sam kaže šta ide u vidžet:** Neo Kit program u svom manifestu navodi koje kontrole idu na vidžet lice (mali raspored sa istim klasama gedžeta, pa sam prati temu). Isti podatak stoji i u ikonici programa kao **tool types** (`WIDGET=large`, `WIDGETPOS=right`), pa može da se promeni iz Ormara, preko *Informacija*, bez diranja programa.
- **Programi iz Linux kutije:** program koji govori MPRIS (muzički i video plejeri) ili ima ikonicu u sistemskoj traci dobija opšte vidžet lice od Nea; ostali idu u ikonicu kao do sada.
- **Lako za računar:** vidžet se iscrtava najviše jednom u sekundi osim dok svira ili dok ga koristiš, a skriven vidžet se ne iscrtava uopšte; ograničenja pločica iz specifikacije (8 MB, izdvojen proces) važe za vidžet deo.
- **Pristupačnost:** svaka kontrola vidžeta ima ime i ulogu preko AT-SPI2, a fokus tastature stiže do vidžeta sa Neo+W (to je već taster stola za vidžete, korak 130).
- **Prvi programi sa vidžet licem:** Gramofon (W2), Sat i tajmer, Kalendar, Beleške, Merač, Vreme, Kalkulator, Pismo (broj nepročitanih), Razgovor (ko je na mreži), qBittorrent u Linux kutiji (brzina preuzimanja), FilmCraft i *Pretvori u…* (napredak renderovanja), Bioskop (mali plejer).

### Inspirisano

- Inspirisano: BeOS Replicants (Be Inc., BeOS R3, 1998; deo programa izvučen da živi na stolu), Android vidžeti na početnom ekranu (Google, Android 1.5, 2009), Amiga Workbench tool types (Commodore, 1985; podešavanja koja stoje u ikonici programa).

## W2: muzički plejer kao vidžet

Gramofon kad se umanji je mali plejer na stolu, kao muzički vidžet na početnom ekranu telefona.

- **Malo lice:** omot, naslov i izvođač, play/pauza, sledeća i prethodna.
- **Veliko lice:** veći omot, traka za premotavanje, jačina zvuka, nasumično i ponavljanje, sledeća pesma, srce za omiljene; prevlačenje omota levo i desno ide na prethodnu i sledeću pesmu.
- **Izgled po temi:** vidžet prati aktivni izgled: Platinum (podrazumevani, sa malim diskom koji se vrti iz Disk režima), Workbench, Ambient, GEOS, Spectrum, Zlatni ormar, ICE ([THEMES.sr.md](THEMES.sr.md)); plus sopstveni **skinovi** plejera: *Džepni* (visoka kartica prenosnog plejera), *Dek* (kasetofon), *Klasik* (mali plejer u traci sa analizatorom spektra).
- **Uvek isti plejer:** to je Gramofon, pa svira biblioteku, CD-ove iz Disk režima, internet radio i podkaste ([MUSIC.sr.md](MUSIC.sr.md), M7) i module preko HippoPlayera (M1).
- **Jedan plejer za sve što svira:** plejer iz Linux kutije (Spotify, Strawberry, kartica u pregledaču) koji govori MPRIS pojavljuje se u istom vidžetu sa svojim omotom, pa postoji jedan muzički vidžet, ne po jedan za svaki program.
- **Pored sata:** verzija u jednom redu (naslov i play/pauza) može da stoji na Traci pored sata (W3).

### Inspirisano

- Inspirisano: Winamp (Nullsoft, Windows, 1997; mali plejer sa skinovima i „windowshade” režim), AmigaAMP (Amiga, 1997; proveriti), telefon Marshall London i njegov muzički plejer na početnom ekranu (Marshall, 2016; proveriti), iPod (Apple, 2001) za omot i kontrole jednim dodirom.

## W3: multimedijalni tasteri, softverski tasteri i glas

Moto: **Muzika svuda i uvek.**

- **Tasteri na tastaturi:** USB HID **Consumer Page** (stranica upotrebe 0x0C): jače, tiše, bez zvuka, play/pauza, sledeća, prethodna, stop, plus nasumično i ponavljanje gde ih tastatura ima, i izbacivanje diska (Disk režim, M7). Isti tasteri i sa Bluetooth tastatura i slušalica (AVRCP), i medijski tasteri sa džojpeda i daljinskih koje deli Koncertni režim.
- **Idu pravom programu:** plejeru koji je poslednji svirao (Gramofon, Bioskop ili MPRIS plejer u Linux kutiji), nikad prozoru koji je slučajno u fokusu. Mali znak na ekranu na sekundu pokaže novu jačinu ili pesmu, u izgledu teme; smanjeno kretanje ga pokazuje bez animacije.
- **Softverska verzija:** mini vidžet sa istim dugmićima (prethodna, play/pauza, sledeća, nasumično, ponavljanje, jačina) koji može da stoji pored sata na Traci, u Neo meniju ili da pluta po stolu. Za tastature bez medijskih tastera: Neo+P play/pauza, Neo+[ i Neo+] prethodna i sledeća, Neo+F10 bez zvuka, Neo+F11 i Neo+F12 tiše i jače (proveriti prema mapi tastera stola; Neo+Tab, H, W, F, M i N su zauzeti).
- **Neo DOS:** `PLAY`, `PAUSE`, `NEXT`, `PREV`, `VOLUME 40`, `VOLUME UP`, `SHUFFLE ON`, `REPEAT ONE`, pa i skripte i Lux portovi u stilu ARexxa mogu da upravljaju muzikom.
- **Osnovne glasovne komande, bez mreže:** *Pusti*, *Pauza*, *Stop*, *Sledeća*, *Prethodna*, *Jače*, *Tiše*, *Bez zvuka*, *Nasumično*, *Ponovi*, prvo na srpskom i engleskom, pa na svakom jeziku za koji postoji model. Mali lokalni prepoznavač govora (Vosk, Apache-2.0, ili whisper.cpp, MIT; proveriti) sa kratkim stalnim spiskom reči, pa radi i na Raspberry Pi 5. Podrazumevano isključeno; uključuje se tasterom „pritisni i govori” ili rečju za buđenje koju sam izabereš; ništa ne ide na servis u oblaku. (Ovo nije Claude integracija, koja ostaje daleka budućnost, nije zagarantovana.)

### Inspirisano

- Inspirisano: Apple Pro Keyboard (Apple, 2000; tasteri za jačinu i izbacivanje), Microsoft Natural Keyboard Pro i USB HID Consumer Page (kraj 1990-ih; proveriti), Amiga tastatura (Commodore, 1985; jedan taster za jedan posao, kao taster Help), stil jednog velikog dugmeta za jačinu kao na Sinclairu i auto-radiju.

## Koraci kodiranja

| Korak | Šta |
| --- | --- |
| 325 | Vidžet režim u stolu i Neo Kitu: umanjenje u vidžet, malo i veliko lice, raspored vidžeta u manifestu programa i tool types, podešavanje po programu, mesto zapamćeno po monitoru |
| 326 | Vidžet lica za prve programe (Sat, Kalendar, Beleške, Merač, Vreme, Kalkulator, Pismo, Razgovor, renderovanje u FilmCraftu, Bioskop); opšta lica za programe iz Linux kutije preko MPRIS-a i ikonica u sistemskoj traci |
| 327 | Muzički vidžet: malo i veliko lice Gramofona, omot, premotavanje, nasumično, ponavljanje, jedan vidžet za svaki MPRIS plejer |
| 328 | Izgledi muzičkog vidžeta za svaku temu i skinovi *Džepni*, *Dek*, *Klasik*; plejer u jednom redu pored sata |
| 329 | Multimedijalni tasteri: HID Consumer Page u drajveru za USB tastaturu, Bluetooth AVRCP, slanje poslednjem plejeru, znak na ekranu, Neo DOS `PLAY`, `NEXT`, `VOLUME` i ostale |
| 330 | Vidžet sa softverskim medijskim tasterima i prečice sa Neo tasterom; osnovne glasovne komande bez mreže („pritisni i govori”, srpski i engleski) |

Koraci 331 i 332 (zvučni sistem, Sonic Weapon) su u [MUSIC.sr.md](MUSIC.sr.md), M8. Oko **9 čovek-meseci** za korake 325 do 330.

**Prvo treba:** menadžer prozora na stolu i klase gedžeta u Neo Kitu (koraci 222 do 232), zvučni server (M8, korak 331), USB HID (urađeno za tastature i miševe, koraci 121 i 122), Bluetooth stek ([BLUETOOTH.sr.md](BLUETOOTH.sr.md)).

**Demo i video (planirano):** HTML demo *Vidžet režim* (SR `neo-vidzeti.html`, EN `neo-widgets.html`) sa programom koji se umanjuje u vidžet, muzičkim vidžetom u više izgleda i medijskim tasterima; kratak video na sledećem render miljokazu, ne sada.

## Koncept hardver (odvojeno)

> Na koncept računarima (Neo 500, 2000, 4000, NeoPocket; koncept hardver, nije potreban) muzički vidžet bi mogao da se prikaže i na malom prednjem ekranu, a dugme za jačinu bi moglo da bude pravo dugme ([CONCEPT-COMPUTER.sr.md](CONCEPT-COMPUTER.sr.md)). Ništa u vidžet režimu ne zavisi od toga.
