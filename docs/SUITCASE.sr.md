# Uvoz sa drugih platformi: Neo Kofer (usvojeno 31. decembra 2026)

**Status: usvojeno** (vlasnik, 31. decembar 2026: *„Upiši sve, kako je predloženo”*), kodirani su prvi delovi 1560, 1563 i 1578 (runda 104, 31. decembar 2026). Koraci 1560 do 1578 su upisani u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). English: [SUITCASE.md](SUITCASE.md).

Pitanje vlasnika: kako poluautomatizovati uvoz podataka i podešavanja sa Windows-a, Linux-a, macOS-a, Androida i iOS-a, da osoba nastavi rad kako je navikla, i kako da Neo bude dobar komšija starom okruženju i olakša razmenu.

## Ideja u tri reda

1. **Spakuj kofer** na starom sistemu: mali skript sa USB stika (ili sa mreže) skupi ono što stari sistem sme da izveze, u fasciklu `NEO-KOFER` sa spiskom `kofer.json`. Ništa ne briše i ništa ne menja na starom sistemu.
2. **Raspakuj kofer** na Neo-u: Neo Vodič (852) pročita kofer (ili Windows particiju, 344, ili Takeout zip, ili rezervnu kopiju telefona), pokaže plan u rečenicama, osoba štiklira, `PRETEND` za probu, izveštaj na kraju.
3. **Živi sa oba sveta**: posle prelaska Neo deli fajlove, kontakte, kalendar i lozinke sa starim računarom i telefonom kroz otvorene formate i protokole, a *Izlazni paket* (823) čini odlazak jednako lakim.

Srpski ugao: *„Spakuj kofer”* kao kod nas kad se seli ili ide u svet i vraća; sva imena, kontakti i stari fajlovi ostaju ispravni na latinici i ćirilici (YUSCII, CP852, Windows-1250 i 1251 u UTF-8), a +381 brojevi se sređuju sami.

## Šta već postoji (ne broji se ponovo)

| Korak | Šta pokriva | Verzija |
|---|---|---|
| 1114, 1115 | Obeleživači (Netscape HTML), istorija, lozinke CSV u Keyring; Firefox i Chromium porodica, i sa Windows particije | 1.0, prvi deo kodiran |
| 1116, 1117 | Safari; IBrowse, AWeb, Wayfarer, Odyssey, OWB | 1.1 |
| 1353, 1354 | Prelazak sa Windows-a: Dokumenti, Slike, Muzika, Video, Radna površina, obeleživači, tastatura, Windows-1250/1251 | 1.0, prvi deo kodiran |
| 1357, 1358 | Windows raspored i izgled Svetlo okno | 1.0 |
| 1195 | *Umesto ovog Windows programa* u Riznici | 1.0, prvi deo kodiran |
| 1200 | Prvo pokretanje za 2 minuta (opciona strana *Dolazim sa…*) | 1.0, prvi deo kodiran |
| 344 | NTFS čitanje i pisanje (Windows particija) | 1.0 |
| 729, 730 | Telefon kablom (MTP/PTP) i Bluetooth; KDE Connect | 1.0 / 1.1 |
| 823, 824 | CalDAV/CardDAV (Radicale), Syncthing, Izlazni paket; Selidba telefona | 1.1 |
| 1306, 1234 | Jedno dugme *Uskladi*; jedno *Pošalji…* (LocalSend) | 1.0 / 1.1 |
| 718 | Kontakti i SMS sa stare SIM kartice | 1.2 |
| 766, 767 | Pero DOCX/ODT/RTF (1.0); CardDAV i CalDAV u Kontaktima i Kalendaru | 1.0 / 1.1 |
| 896 | Izvoz i uvoz Mozga | 1.1 |
| 907 | Porodični kalendar sa slavom | 1.1 |
| 366 do 369 | Pomoć *Ako dolaziš sa…* (COMING-FROM) | 1.0 |
| nit o zvuku, 1530 do 1559 | Liste sa striming servisa (Spotify, Apple Music, YouTube Music u M3U/XSPF preko CSV-a), Last.fm i ListenBrainz istorija | u predlogu |

## Koraci 1560 do 1578

Format kolone: *šta se uvozi* · *sa kog sistema* · *preko čega*. Svaki korak ima prozor (stavka u Neo meniju *Dolazim sa…* i *Datoteka › Uvezi…* u programu), Neo DOS komandu i Neo BASIC poziv, po pravilu „lako na vrhu, moć ispod”.

| Korak | Šta se uvozi | Sa kog sistema | Format / put | Korist za korisnika | Gde u Neo-u / komanda | Inspired by | Verzija | č-m |
|---|---|---|---|---|---|---|---|---|
| **1560** | **Kofer za Windows**: spisak programa (`winget export`), Wi-Fi mreže sa lozinkama (`netsh wlan export … key=clear`, samo uz pristanak), pozadina, boja naglaska, rasporedi tastature, brzina miša i duplog klika, smer točkića, region i format datuma, korisnički fontovi (ne sistemski), gde su Outlook PST i Thunderbird profil, otvara stranice za izvoz u svakom pregledaču | Windows 10 i 11 | PowerShell skript sa stika, potpisan, samo čita; fascikla `NEO-KOFER` + `kofer.json` | Jedan dvoklik na starom PC-ju, i sve što Windows sme da da nalazi se na stiku | `NEO-KOFER\Spakuj.cmd`; na Neo-u `KOFER RASPAKUJ` (EN `SUITCASE UNPACK`) | Windows Easy Transfer (Microsoft, Windows Vista, 2007); User State Migration Tool (Microsoft, Windows, 2000-e) | 1.0 | 1,5 |
| **1561** | **Kofer za Mac**: podešavanja (prirodan smer skrolovanja, ponavljanje tastera, trackpad, Dock strana), kontakti u VCF i kalendari u ICS preko AppleScript-a, Mail u mbox, Music `Library.xml`, spisak programa (`/Applications`, `brew bundle dump`), podsetnik za CSV iz aplikacije Passwords, Safari profil (1116) | macOS 12 i noviji | zsh skript sa stika, samo čita; isti `kofer.json` | Mac korisnik dobije svoj smer skrolovanja, prečice i podatke bez traženja po menijima | `NEO-KOFER/Spakuj.command`; `KOFER RASPAKUJ` | Migration Assistant (Apple, Mac OS X 10.3, 2003) | 1.1 | 1,5 |
| **1562** | **Kofer za Linux**: GNOME `dconf dump`, KDE `*rc` fajlovi, korisnički fontovi, spisak Flatpak i paketa, Thunderbird i Evolution profili, NetworkManager mreže (uz `sudo`, uz pristanak) | Ubuntu, Fedora, Mint, Debian, Arch | sh skript; `kofer.json` | Linux korisnik zadrži prečice, fontove i programe (isti Flatpak u Linux kutiji) | `Spakuj.sh`; `KOFER RASPAKUJ` | Mackup (Laurent Raufaste, 2013); chezmoi (Tom Payne, 2018) | 1.1 | 1 |
| **1563** | **Raspakuj kofer: prevod navika**: čita kofer, Windows particiju (344), Takeout zip ili rezervnu kopiju telefona; tabela *kako je bilo → kako je u Neo-u*: smer točkića, dupli klik, ponavljanje tastera, 24 ili 12 sati, oblik datuma, pozadina na sto, boja naglaska → najbliža boja izgleda, prikačeni programi → start meni, podrazumevani pregledač i pošta → Putnik i Pismo; proširuje 1353 na sve izvore | svi | `kofer.json`, Takeout, particija | Prvi dan na Neo-u izgleda i ponaša se „kao kod kuće”, a osoba vidi svaku promenu pre *Počni* | Neo meni › *Dolazim sa…* (Windows, Mac, Linux, Android, iPhone); `KOFER RASPAKUJ PRETEND`; Neo BASIC `SUITCASE UNPACK` | Windows Easy Transfer (Microsoft, 2007); Data Transfer Project (Google, Microsoft, Facebook, Twitter, 2018) | 1.0 | 2 |
| **1564** | **Prečice kao na staroj platformi**: profili prečica Windows, Mac, Linux (GNOME/KDE) i Amiga; Mac profil stavlja Cmd navike na Win taster; radi uz rasporede iz 1357 | Windows, macOS, Linux | profil u `ENVARC:keys/` | Prsti rade isto kao juče, bez učenja od nule | Podešavanja › Tastatura › *Prečice kao na…*; `KEYS PROFILE MAC` | šeme prečica u KDE Plasma (KDE, 2000-e); Kinto.sh (Ben Reaves, Linux, 2019) | 1.0 | 1 |
| **1565** | **Programi i njihova podešavanja**: spisak programa iz kofera → *Umesto* (1195) i jedan klik u Riznici; podešavanja otvorenih programa koja prelaze 1:1 (VLC, LibreOffice, GIMP, Inkscape, OBS, Thunderbird, Firefox) u Linux kutiju | Windows, macOS, Linux | `winget` JSON, `brew` lista, Flatpak lista, fascikle podešavanja | Isti programi ili najbliže zamene, sa istim podešavanjima, bez ručnog traženja | Riznica › *Sa mog starog računara*; `KOFER PROGRAMI` | winget import (Microsoft, Windows, 2020); Ninite (Secure By Design, Windows, 2008) | 1.0 | 1,5 |
| **1566** | **Kontakti**: vCard 2.1, 3.0 i 4.0, CSV iz Outlook-a i Gmail-a (mapiranje kolona), spajanje duplikata, +381 brojevi, ime na latinici i ćirilici | Windows (Outlook, People), macOS Contacts, Android (izvoz VCF), iPhone (iCloud.com izvoz vCard), Google Takeout | VCF, CSV, stik ili mreža | Telefonski imenik i adrese na jednom mestu odmah, i u Pismu i Razgovoru | Kontakti › Datoteka › *Uvezi…*; `KONTAKTI UVEZI <fajl>` (EN `CONTACTS IMPORT`) | vCard (Versit Consortium, 1995) | 1.0 | 1,5 |
| **1567** | **Kalendar**: ICS sa ponavljanjima i vremenskim zonama, pretplata na ICS adresu (praznici, škola), prepoznavanje slave i rođendana za 907 | Outlook, Google Calendar (Takeout ili tajna ICS adresa), iCloud, Thunderbird | ICS, webcal | Nijedan sastanak ni rođendan ne nestane sa selidbom | Kalendar › *Uvezi…*; `KALENDAR UVEZI` | iCalendar (IETF RFC 2445, 1998) | 1.0 | 1 |
| **1568** | **Pošta, osnova**: nalog preko IMAP-a (Gmail i Outlook.com OAuth2 ili lozinka za aplikaciju, iCloud lozinka za aplikaciju, domaći provajderi), uvoz lokalnog mbox, EML i EMLX, Thunderbird profil; adrese idu u Kontakte | svi | IMAP, mbox, EML | Sva stara pošta i fascikle u Pismu, i dalje na serveru | Pismo › *Dodaj nalog* / *Uvezi…*; `PISMO UVEZI` | Thunderbird Import (Mozilla, 2004); YAM uvoz (Amiga, 1995) | 1.0 | 1,5 |
| **1569** | **Outlook PST i OST**: lokalne arhive bez Outlook-a, kroz libpff | Windows (Outlook 2003 i noviji) | PST, OST (sa Windows particije ili iz kofera) | Godine arhivirane pošte nisu zaključane u Outlook-u | Pismo › *Uvezi…* › Outlook arhiva; `PISMO UVEZI PST` | libpff (Joachim Metz, 2008); readpst (libpst, 2000-e) | 1.1 | 1 |
| **1570** | **Lozinke i dvostepena prijava u Ključaru**: CSV iz Chrome-a, Edge-a, Firefox-a, Apple Passwords, Bitwarden-a, LastPass-a, 1Password (1PUX); KeePass KDBX za čitanje i pisanje kao zajednički format sa telefonom (KeePassDX, Strongbox); TOTP iz Aegis i 2FAS izvoza i iz Google Authenticator QR koda za prenos (kamera, 738); Wi-Fi sa telefona skeniranjem QR koda | svi + Android, iPhone | CSV (briše se posle uvoza), KDBX, JSON, QR | Prijave rade od prvog dana; jedna baza lozinki i na Neo-u i na telefonu | Ključar › *Uvezi…*; `KEYRING IMPORT <fajl>`, `KEYRING OPEN <kdbx>` | KeePass (Dominik Reichl, Windows, 2003); Aegis Authenticator (Beem Development, Android, 2019) | 1.0 | 1,5 |
| **1571** | **Fotografije i video**: Slike i biblioteka Apple Photos (originali iz `.photoslibrary`, Live Photo par), Google Takeout Photos sa JSON pratiocima (vraća datum i mesto u EXIF), iCloud Photos kroz kopiju sa privacy.apple.com ili iCloud za Windows, albumi iz metapodataka, duplikati; HEIC kroz opcioni paket kodeka | Windows, macOS, Android, iPhone, Google, iCloud | fajlovi + JSON, MTP/PTP (729) | Cela porodična arhiva sa pravim datumima i albumima u Albumu | Album › *Uvezi…* › Google / Apple / telefon; `ALBUM UVEZI` | Google Takeout (Google, 2011); uvoz u digiKam-u (KDE, 2001) | 1.0 | 2 |
| **1572** | **Muzika sa diska**: fajlovi + iTunes/Music `Library.xml`, Windows Media Player `.wpl`, `.m3u`/`.pls`, foobar2000, Rhythmbox, Strawberry; ocene i broj puštanja; kupovine iz iTunes Store posle 2009 (bez DRM) | Windows, macOS, Linux | fajlovi, XML, M3U | Biblioteka u Gramofonu sa istim listama i ocenama. Liste sa striming servisa: korak Gramofona iz bloka 1530 do 1559 | Gramofon › *Uvezi biblioteku…*; `GRAMOFON UVEZI` | uvoz biblioteke u iTunes-u (Apple, 2001) | 1.0 | 1 |
| **1573** | **Beleške**: Google Keep (Takeout JSON/HTML), Evernote ENEX, Apple Notes (AppleScript u HTML iz kofera 1561), OneNote (samo preko izvoza stranica u DOCX/PDF), Obsidian, Joplin i Simplenote Markdown | svi | ENEX, JSON, HTML, Markdown | Beleške sa slikama i oznakama u Beleškama (821) | Beleške › *Uvezi…*; `BELESKE UVEZI` | Joplin ENEX uvoz (Laurent Cozic, 2017) | 1.1 | 1,5 |
| **1574** | **Telefon, istorija**: Android: SMS i pozivi kroz KDE Connect ili XML iz *SMS Backup & Restore*; WhatsApp izvoz po razgovoru (TXT + medija) i Telegram Desktop JSON kao arhiva za čitanje; iPhone: lokalna rezervna kopija iz iTunes-a ili Finder-a (bez šifre ili sa korisnikovom šifrom kopije) kroz libimobiledevice: kontakti, SMS i iMessage, beleške, pozivi, fotografije; Zdravlje `export.xml` po želji. Proširuje Selidbu 824 | Android, iPhone | XML, ZIP, rezervna kopija | Poruke i pozivi nisu izgubljeni kad telefon ode ili se menja | Podešavanja › Telefon › *Uvezi istoriju*; `PHONE IMPORT` | libimobiledevice (Martin Szulecki i drugi, Linux, 2007); SMS Backup & Restore (SyncTech, Android, 2010) | 1.1 | 2,5 |
| **1575** | **Nalozi u oblaku, samo na zahtev**: kontakti i kalendar sa iCloud-a (CardDAV/CalDAV + lozinka za aplikaciju) i Google-a (OAuth2), Nextcloud; Google Data Portability API za EU korisnike (Google traži proverenu aplikaciju); OneDrive, Google Drive i Dropbox kao disk u Ormaru kroz rclone | iCloud, Google, Microsoft, Nextcloud | CardDAV, CalDAV, OAuth2, rclone | Ko ne želi selidbu u jednom danu, radi postepeno, a stari nalog ostaje živ | Podešavanja › Nalozi; `ACCOUNT ADD ICLOUD`, `MOUNT GDRIVE:` | rclone (Nick Craig-Wood, 2012); DAVx5 (bitfire, Android, 2014) | 1.1 | 2 |
| **1576** | **Igre i pozicije**: Steam biblioteka sa Windows particije prepoznata za Steam u Linux kutiji (1.2), GOG instalacije, sačuvane pozicije poznatih igara po Ludusavi manifestu, sopstvene pozicije emulatora (RetroArch) | Windows, Linux | fajlovi, Ludusavi manifest | Igrač nastavlja od istog nivoa | Arkada › *Uvezi sačuvane igre*; `GAMES IMPORT SAVES` | Ludusavi (Matthew Kennerly, 2020); GameSave Manager (InsaneMatt, Windows, 2010-e) | 1.1 | 1 |
| **1577** | **Dobar komšija posle prelaska**: čarobnjak za deljenu fasciklu sa Windows-om i Mac-om (Samba), uparivanje QR kodom sa telefonom i starim PC-jem (Syncthing, LocalSend, KDE Connect), stik u exFAT podrazumevano, *Otvori u Windows-u* kroz dual boot (673), isti otvoreni formati (ODF, DOCX, PDF, VCF, ICS, KDBX, Markdown), i *Izlazni paket* (823) da je odlazak jednako lak | Windows, macOS, Linux, Android, iPhone | SMB, Syncthing, LocalSend, KDE Connect | Neo ne traži da se baci staro; svi uređaji u kući se razumeju | Ormar › *Podeli sa…*; Neo meni › *Moji drugi uređaji*; `SHARE FOLDER`, `PAIR` | Samba (Andrew Tridgell, 1992); AirDrop (Apple, Mac OS X 10.7, 2011); LocalSend (Tien Do Nam, 2022) | 1.0 | 1,5 |
| **1578** | **Stari srpski fajlovi i pisma u svakom uvozu**: prepoznavanje YUSCII (7-bitni ČĆŽŠĐ), CP852 i CP855 (DOS), Windows-1250 i 1251, Mac CE i MacCyrillic, i imena fajlova iz starih ZIP-ova; stari `.doc` sa YU fontovima u Unicode; kontakti i albumi pokazuju ime i u drugom pismu; strane *Ako dolaziš sa…* (366 do 369) se osvežavaju za svaku platformu | svi | uchardet + sopstvene tabele | Ništa ne izađe kao „è¹æ” ni kao kvadratići | radi samo u svakom uvozu; `CHARSET GUESS <fajl>`, `CHARSET FIX` | YUSCII (JUS I.B1.002, Jugoslavija, 1980-e); uchardet (freedesktop.org, 2015) | 1.0 | 1 |

**Zbir:** 1.0 = 1560, 1563 do 1568, 1570 do 1572, 1577, 1578 → **17 č-m**; 1.1 = 1561, 1562, 1569, 1573 do 1576 → **10,5 č-m**; ukupno **27,5 č-m**.

## Šta je nemoguće ili nije dozvoljeno, i šta je dozvoljeno

| Oblast | Ne može / ne sme | Zašto | Šta Neo radi umesto toga (dozvoljeno) |
|---|---|---|---|
| Muzika, filmovi i knjige sa DRM-om | Apple Music, Spotify i Tidal preuzimanja, stari iTunes `.m4p`, Kindle, Audible AAX, Netflix | Zaobilaženje tehničkih mera zaštite je zabranjeno (DMCA §1201, SAD; Direktiva 2001/29/EZ čl. 6, EU; srpski Zakon o autorskom i srodnim pravima, tehničke mere) | Uvoz lista i metapodataka; fajlovi bez DRM-a (iTunes Plus posle 2009, Bandcamp, GOG, Qobuz) se uvoze normalno |
| Lozinke Chromium porodice na Windows-u | Dešifrovanje sa diska (DPAPI, od Chrome 127, 2024, i App-Bound Encryption) | To bi bilo probijanje bezbednosne zaštite, i ne sme da postoji u OS-u | CSV izvoz iz pregledača (1114) i Ključar (1570) |
| iCloud Keychain | Nema otvorenog API-ja | Apple ne daje pristup | CSV izvoz iz aplikacije Passwords (macOS 15 i iOS 18, 2024) |
| iMessage, FaceTime | Nema protokola za treće strane | zatvoren servis | Čitanje sopstvene lokalne rezervne kopije iPhone-a (1574), samo za arhivu |
| WhatsApp, Viber, Signal | Šifrovane kopije na Google Drive-u i iCloud-u; nema API-ja za istoriju | zatvoreni servisi, šifrovanje | WhatsApp izvoz po razgovoru, Telegram Desktop izvoz (1574); Signal i Viber: nema |
| Microsoft Authenticator | Nema izvoza | zatvoren | Ponovno uključivanje dvostepene prijave po sajtu, sa spiskom koraka |
| Podaci Android aplikacija bez root-a | `adb backup` napušten (Android 12, 2021) | sistem i aplikacije ga ne dozvoljavaju | Takeout, KDE Connect, izvoz iz svake aplikacije |
| Google i iCloud „kopiraj sve” | Nema jednog otvorenog API-ja za sve | Takeout i privacy.apple.com su ručni; Google Data Portability API važi samo za EU/EEA i traži proverenu aplikaciju | Takeout zip i kopija sa privacy.apple.com idu kroz 1563; CalDAV i CardDAV (1575) su otvoreni |
| Windows i Office licence | Ne prenose se | licenca vezana za Microsoft | *Umesto* (1195), i Windows ostaje na svojoj particiji |
| Microsoft fontovi (Calibri, Segoe, Cambria) | Ne kopiraju se na drugi OS | licenca fonta | Fontovi iste širine: Carlito umesto Calibri, Caladea umesto Cambria, Liberation (631); fontove koje je osoba kupila nudimo uz pitanje o licenci |
| Wi-Fi lozinke sa ugašene Windows particije | Dešifrovanje SYSTEM DPAPI ključeva | probijanje zaštite | `netsh … key=clear` u Koferu 1560, uz pristanak; QR kod sa telefona |
| BitLocker particija | Čitanje bez ključa | šifrovanje | Čitanje uz ključ za oporavak koji osoba ukuca (dislocker); podsetnik da ga zapiše |
| HEIC (HEVC) | Isporuka dekodera u osnovnom ISO-u | patenti HEVC-a | Opcioni paket kodeka koji osoba sama uključi; JPEG kopije sa iPhone-a (*Automatski* pri prenosu) |
| Sačuvane pozicije sa konzola | PlayStation, Xbox, Switch | zaključani formati | ništa; samo igre na PC-ju i emulatori sa sopstvenim pozicijama |
| Čitanje registra i fajlova svog Windows-a, Mac-a ili Linux-a | **dozvoljeno** | to su podaci same osobe (hivex, plist, dconf) | 1560 do 1563 |
| Lokalna rezervna kopija svog iPhone-a | **dozvoljeno** uz šifru kopije koju osoba zna | svoji podaci, otvoreni alati | 1574 |

## Odluke (usvojeno kako je predloženo)

| Pitanje | Predlog |
|---|---|
| D1. Usvajaš li sve korake 1560 do 1578? | Da, kako je u tabeli |
| D2. Ime: *Neo Kofer* (EN *Neo Suitcase*), komande `KOFER SPAKUJ` / `KOFER RASPAKUJ`? | Da |
| D3. Skript za Windows i Mac kao jedini „program” na starom sistemu, potpisan, samo čita? | Da, bez instalacije |
| D4. Nalozi u oblaku (1575) u 1.1, isključeni dok ih osoba ne uključi? | Da |

Pravila koja važe: svaka funkcija dobija stavku u Neo meniju i pull-down meniju; docs SR i EN; korak u ROADMAP, tabela veličina i lista planiranih updatea; demo HTML i video na milestone-u; funkcije idu u postojeće programe (Vodič, Kontakti, Kalendar, Pismo, Ključar, Album, Gramofon, Beleške, Arkada, Ormar), ne u nove aplikacije.
