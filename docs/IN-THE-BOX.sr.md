# Šta je u kutiji: NBPOS prema osnovnoj instalaciji Windows 11, macOS-a i Ubuntu-a

[English](IN-THE-BOX.md) · **Srpski** · Dodato 12. decembra 2026.

Vlasnik je tražio jednu tabelu **svih alata koji dolaze u kutiji** sa NBPOS-om, naspram onoga što **osnovna instalacija** tri velika sistema daje prvog dana, pre nego što bilo šta preuzmete. Ova strana raste iz [COMPARISON.sr.md](COMPARISON.sr.md), koja ocenjuje iste sisteme u osam kategorija.

## Kako čitati ovu stranu

- **Konkurenti, provereno 12. decembra 2026:** Windows 11 verzija 25H2, macOS 27 Golden Gate, Ubuntu 26.04 LTS (Desktop). Računa se samo ono što dolazi sa sistemom, ne ono što se kasnije preuzima.
- **Svaka tvrdnja o konkurentu ima izvor** u uglastim zagradama, na primer [W1]; spisak je na kraju. Tvrdnje za koje nismo mogli da pročitamo zvaničan izvor označene su ***proveriti***. **Red sa oznakom *proveriti* ne ide u promo** dok ga neko ne potvrdi na stranici samog proizvođača.
- **NBPOS kolone su plan**, podeljen po verzijama: **1.0**, **1.1** i **1.2**. "Isto" znači da verzija zadržava ono što ima kolona levo od nje. Današnji NBPOS je rana verzija (prvi sto, Neo DOS, mali alati, instaler, testiran u QEMU-u i na jednom pravom računaru); vidi [STATUS.sr.md](STATUS.sr.md). Gde nešto već radi danas, u polju piše **(radi danas)**.
- Ova strana ne dodaje nove korake u roadmap. Brojevi koraka upućuju na [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) i [FEATURES.sr.md](FEATURES.sr.md).

## 1. Programi u kutiji

| Posao | NBPOS 1.0 | NBPOS 1.1 | NBPOS 1.2 | Windows 11 | macOS 27 | Ubuntu 26.04 |
| --- | --- | --- | --- | --- | --- | --- |
| Veb pregledač | Putnik, pregledač (WebKit, korak 894), privatnost, kartice koje spavaju, ćirilica/latinica jednim klikom (koraci 700 do 703) | + Tor prozor, kontejneri, odbrana na ulazu sa Karantinom (704 do 707) | Tri pogona: WebKit, pa Gecko, pa Chromium | Microsoft Edge, Bing kao podrazumevana pretraga [W7] | Safari [M1]; podrazumevana pretraga *proveriti* | Firefox *proveriti* (Ubuntu navodi Firefox među aplikacijama, ne kao unapred instaliran [U3]) |
| Podrazumevana pretraga | Mojeek, bez AI odgovora; DuckDuckGo NoAI na jedan klik | Isto | Isto | Bing [W7] | *proveriti* | *proveriti* |
| Pošta | Pismo | Isto | Isto | Outlook (novi) [W2]; stari Mail i Calendar ugašeni 31. 12. 2024. [W1] | Mail [M1] | Thunderbird u punom skupu [U1] |
| Pisanje, tabele, slajdovi | Pero, Abakus, Platno i Pozornica | + Pero čita i piše podskup ODT i DOCX; LibreOffice kao opcioni paket (spisak kandidata za 1.1) | Isto | Notepad [W2]; WordPad uklonjen u 24H2 [W3]; aplikacija Microsoft 365 Copilot (MicrosoftOfficeHub) [W2] | Pages, Numbers, Keynote, TextEdit (neke možda iz App Store-a) [M1] | LibreOffice u punom skupu [U1] |
| PDF i e-knjige | Listaj (PDF, EPUB, stripovi) | Isto | Isto | *proveriti* | Preview, Books [M1] | Papers [U1] |
| Fotografije | Album (osnova gThumb) i NeoPhoto (GIMP, Inkscape) u Linux kutiji sa Neo izgledom (723 do 727) | + nativni Neo izgled (728) | Isto | Photos, Paint [W2] | Photos, Preview, Photo Booth, Image Playground [M1] | Image Viewer (Loupe) [U1] |
| Montaža videa | NeoFilm (osnova Kdenlive) | + nativni izgled (728) | Isto | Clipchamp [W2] | iMovie (možda iz App Store-a) [M1] | nije nađeno, *proveriti* |
| Muzika i zvuk | Gramofon sa traker režimom, Talas, Bubnjevi | Isto | Isto | Media Player, Sound Recorder [W2] | Music, GarageBand, Voice Memos [M1] | Rhythmbox u punom skupu [U1] |
| Video plejer | Bioskop (mpv) | Isto | Isto | Media Player [W2] | QuickTime Player, TV [M1] | Showtime u punom skupu [U1] |
| Snimak ekrana | `GRAB`, `RECORD` **(radi danas)** | Isto | Isto | Snipping Tool (ScreenSketch) [W2] | Screenshot [M1] | *proveriti* |
| Rezervna kopija | Vremeplov na vaš disk, sa pregledom pre vraćanja | Isto | Isto | Windows Backup (na OneDrive), File History, tačke vraćanja [W4] | Time Machine *proveriti* (nije u spisku aplikacija, nalazi se u Podešavanjima) | Déjà Dup u punom skupu [U1] |
| Lozinke | Ključar (KeePassXC format) | Isto | Isto | *proveriti* | Passwords [M1] | *proveriti* |
| Kalendar, kontakti, beleške | Rokovnik; DreamCatcher (mapa uma, beleške) | Isto | Isto | Outlook, To Do, Sticky Notes [W2] | Calendar, Contacts, Notes, Stickies, Reminders, Freeform [M1] | GNOME Calendar u punom skupu [U1] |
| Mape | Mapa, bez interneta (OpenStreetMap) | Isto | Isto | *proveriti* | Maps [M1] | *proveriti* |
| Prevod | Otvoreni prevod desnim klikom, bez interneta | Isto | Isto | *proveriti* | Sistemski prevod; srpski nije u spisku [M3] | *proveriti* |
| Asistent (AI) | nema, po pravilu | nema | Mozak (pamćenje, bez modela, [BRAIN.sr.md](BRAIN.sr.md)); Pitaj Neo: otvoreni model na vašem računaru, isključen dok ga ne uključite (668 do 672) | Copilot unapred instaliran [W2] | Apple Intelligence, Image Playground [M1]; srpski nije među jezicima [M3] | *proveriti* |
| Pozivi i ćaskanje | Sastanak (Jitsi), Razgovor na lokalnoj mreži bez naloga | Isto | Isto | Teams [W2] | FaceTime, Messages, Phone [M1] | *proveriti* |
| Igre i retro | Arkada (MAME, DOSBox, ScummVM, RetroArch), Školsko zvono, Open Games Pack u Linux kutiji | + nativni portovi otvorenih igara (566 do 571) | Isto | Solitaire Collection, Xbox aplikacija [W2] | Chess, Apple Games [M1] | *proveriti* |
| Učenje programiranja | Neo BASIC, Neo DOS **(Neo DOS radi danas)** | + Application SDK | + asembler gde merenje pokaže korist (695) | Windows Terminal [W2] | Terminal, Script Editor, Automator, Shortcuts [M1] | Terminal (Ptyxis) [U1] |
| Nadzor sistema | Domar, Merač **(Merač radi danas)** | + kartica Brzina u Meraču (662) | Isto | Task Manager *proveriti* | Activity Monitor [M1] | Resources, Sysprof [U1] |

## 2. Privatnost i bezbednost prvog dana

| Tačka | NBPOS 1.0 | NBPOS 1.1 | NBPOS 1.2 | Windows 11 | macOS 27 | Ubuntu 26.04 |
| --- | --- | --- | --- | --- | --- | --- |
| Onlajn nalog za podešavanje | nikad | nikad | nikad | Home i Pro za ličnu upotrebu traže internet i Microsoft nalog [W1] | *proveriti* | *proveriti* |
| Šifrovanje diska | Trezor (šifrovana fascikla), zaključavanje fascikle (fscrypt) | + ključevi u TPM čipu, otisak prsta, FIDO2 (641) | Isto | Automatsko šifrovanje uređaja se aktivira tek posle prijave Microsoft ili Entra nalogom, ne sa lokalnim nalogom [W5] | Podaci na Apple silicon računarima su automatski šifrovani; FileVault dodaje sloj [M4] | Šifrovanje celog diska preko TPM-a, opciono pri instalaciji [U1] |
| Zaštitni zid i odlazni saobraćaj | Brava: prava po programu, dnevnik odlaznog saobraćaja | + WireGuard VPN, isključen podrazumevano (706) | Isto | *proveriti* | Ugrađen zaštitni zid; podrazumevano stanje *proveriti* [M5] | ufw je na početku isključen [U2] |
| Zlonamerni programi | potpisan sistem samo za čitanje, kartica dozvola pre prvog pokretanja | + Karantin za preuzimanja sa ClamAV-om (707) | Isto | *proveriti* | *proveriti* | *proveriti* |
| Podaci o korišćenju koji se šalju | ništa u pozadini bez vašeg "da" | Isto | Isto | *proveriti* | *proveriti* | Ubuntu Insights, samo uz pristanak [U1] |
| AI u oblaku | nema | nema | nema; asistent radi na vašem računaru | Copilot unapred instaliran [W2] | Apple Intelligence [M1]; gde radi *proveriti* | nije nađeno, *proveriti* |
| Uklanjanje unapred instaliranog | svaki program može da se ukloni | Isto | Isto | Pravilo za uklanjanje Store aplikacija, samo Enterprise i Education 25H2 [W2] | *proveriti* | *proveriti* |

## 3. Uređaji i hardver

| Tačka | NBPOS 1.0 | NBPOS 1.1 | NBPOS 1.2 | Windows 11 | macOS 27 | Ubuntu 26.04 |
| --- | --- | --- | --- | --- | --- | --- |
| Procesori | x86_64 (referenca AMD Zen 2 i Intel 10. generacije); ARM: Raspberry Pi 5 kao cilj, **netestirano na pravim pločama** | + podešeno za jake AMD, Intel i ARM procesore (658 do 662) | Isto | 64-bitni, 2 jezgra, 1 GHz, 4 GB RAM, 64 GB disk, UEFI Secure Boot, TPM 2.0 [W1] | Navedeni su samo Mac računari sa Apple silicon čipom [M2] | x86_64 i zvanični opšti ARM64 desktop ISO; prva podrška za Snapdragon X Elite; slike za Raspberry Pi [U1] |
| Stariji i noviji hardver | savremeni PC, USB 3, NVMe, SATA **(USB, NVMe i SATA rade danas)** | 2000 do 2027: USB 1 i 2, starije grafičke i mrežne kartice, FireWire, diskete, serijski portovi, Thunderbolt, laptopovi (635 do 654) | Isto | Vidi zahteve [W1] | Vidi spisak [M2] | *proveriti* |
| Mreža | LAN i Wi-Fi (625, prvi deo kodiran) | + starije žične i Wi-Fi kartice (650, 651) | Isto | *proveriti* | *proveriti* | Instaler nudi Wi-Fi drajvere trećih strana [U1] |
| Štampači i skeneri | štampači (*plan, korake potvrditi*) | + skeneri bez drajvera, eSCL i WSD (647) | Isto | *proveriti* | Print Center, Image Capture [M1] | *proveriti* |
| Telefon | fajlovi sa telefona kablom i Bluetooth-om (729, plan) | + razmena preko KDE Connect-a (730) | Isto | Phone Link *proveriti* | iPhone Mirroring, Phone [M1] | *proveriti* |
| VR i mešovita stvarnost | nema | nema | OpenXR preko Monado-a (663 do 667) | Windows Mixed Reality uklonjen u 24H2 [W3] | *proveriti* | *proveriti* |

## 4. Pomoć, uputstva i jezik

| Tačka | NBPOS 1.0 | NBPOS 1.1 | NBPOS 1.2 | Windows 11 | macOS 27 | Ubuntu 26.04 |
| --- | --- | --- | --- | --- | --- | --- |
| Pomoć | program Pomoć, F1, slike pravog ekrana, strane *Ako dolazite sa…*, bez interneta; beta priručnik u HTML-u i PDF-u **(radi danas)** | + uputstva za svaki program na srpskom i engleskom | Isto | pretraga na traci zadataka, aplikacija *Get Help*, support.microsoft.com [W8] | aplikacija Tips [M1]; macOS User Guide na mreži [M1] | *proveriti* |
| Srpski | latinica i ćirilica svuda, srpski rasporedi tastature **(rasporedi rade danas)** | Isto | + promena jezika uživo za svaki otvoren prozor | Srpski (latinica) pun jezički paket, srpski (ćirilica) kao paket interfejsa [W6] | Apple-ov spisak sistemskih jezika za macOS 27 navodi hrvatski, ali ne i srpski; srpski rasporedi tastature (latinica i ćirilica) postoje [M3]; korisnici iPhone-a su vlasniku 12. decembra 2026. potvrdili da iOS nudi srpski, pa ovo ne ide u promo dok se ne proveri na Mac-u | *proveriti* |

## Šta sme u promo

**Samo redovi sa izvorom.** Na primer, danas sa izvorom možemo da kažemo:

- NBPOS nikad ne traži onlajn nalog; Windows 11 Home i Pro za ličnu upotrebu traže [W1].
- NBPOS nema AI u oblaku; Windows 11 dolazi sa Copilot-om [W2].
- NBPOS 1.2 planira VR preko otvorenog OpenXR-a; Windows 11 je uklonio Windows Mixed Reality u 24H2 [W3].

**Izbačeno iz promoa 12. decembra 2026:** rečenica o srpskom u macOS-u, jer vlasnik vidi srpski na iOS-u; vraća se tek kad neko proveri na pravom Mac-u.

**Fer ograničenja idu uz prednosti** (31. decembar 2026): gde god promo nabraja šta Neo radi, kratak tekst *Fer ograničenja* iz [FAIR-LIMITS.sr.md](FAIR-LIMITS.sr.md) ide na istu stranu ili na kraj videa, uz vezu na [WHAT-DOES-NOT-WORK.sr.md](WHAT-DOES-NOT-WORK.sr.md). Bez superlativa o drugim proizvodima.

**Još ne za promo:** svako polje *proveriti* i svako NBPOS polje koje je plan. Uz svaku NBPOS funkciju koja nema oznaku **(radi danas)** napisati "planirano za 1.0" (ili 1.1, 1.2).

## Izvori (pročitano 12. decembra 2026)

Isti izvori kao u engleskoj verziji ([IN-THE-BOX.md](IN-THE-BOX.md), odeljak Sources):

- [W1] Microsoft, *Windows 11 Specs and System Requirements*, https://www.microsoft.com/en-us/windows/windows-11-specifications
- [W2] Microsoft, *Policy-Based Removal of Pre-installed Microsoft Store Apps* (Windows 11 25H2), https://support.microsoft.com/en-us/servicing/os/windows/docs/2025/08/policy-based-removal-of-pre-installed-microsoft-store-apps
- [W3] Microsoft Learn, *Features and functionality removed in Windows client*, https://learn.microsoft.com/en-us/windows/whats-new/removed-features
- [W4] Microsoft, *Backup, restore, and recovery in Windows*, https://support.microsoft.com/en-us/windows/experience/backup-recovery/backup-restore-and-recovery-in-windows
- [W5] Microsoft Learn, *BitLocker drive encryption in Windows 11 for OEMs*, https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/oem-bitlocker
- [W6] Microsoft Learn, *Available Language Packs for Windows*, https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/available-language-packs-for-windows?view=windows-11
- [W7] Microsoft, *Change your default search engine in Microsoft Edge*, https://support.microsoft.com/en-us/edge/change-your-default-search-engine-in-microsoft-edge
- [W8] Microsoft, *How to get help in Windows*, https://support.microsoft.com/en-us/windows/how-to-get-help-in-windows-711b6492-0435-0038-8706-7c6b0feb200a
- [M1] Apple, *Apps included on your Mac* (vodič za macOS 27), https://support.apple.com/guide/mac-help/mchl110b00b7
- [M2] Apple, *macOS 27 Golden Gate is compatible with these computers*, https://support.apple.com/en-us/127255
- [M3] Apple, *macOS Feature Availability*, https://www.apple.com/ph/macos/feature-availability/
- [M4] Apple, *Protect data on your Mac with FileVault*, https://support.apple.com/guide/mac-help/protect-data-on-your-mac-with-filevault-mh11785/mac
- [M5] Apple, *Block connections to your Mac with a firewall*, https://support.apple.com/guide/mac-help/block-connections-to-your-mac-with-a-firewall-mh34041/mac
- [U1] Canonical, *Ubuntu 26.04 LTS summary for LTS users* (napomene uz izdanje), https://documentation.ubuntu.com/release-notes/26.04/summary-for-lts-users/ . "Pun skup" su aplikacije za koje napomene kažu da su izostavljene iz minimalnog skupa (Thunderbird, LibreOffice, Rhythmbox, GNOME Calendar, Showtime, Déjà Dup); koji od dva izbora u instaleru je podrazumevan, *proveriti*.
- [U2] Canonical, *Firewalls* (dokumentacija za Ubuntu Server), https://ubuntu.com/server/docs/how-to/security/firewalls/
- [U3] Canonical, *Ubuntu Desktop*, https://ubuntu.com/desktop

Vidi i: [COMPARISON.sr.md](COMPARISON.sr.md), [FEATURES.sr.md](FEATURES.sr.md), [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md).
