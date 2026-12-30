# Šta Neo može da nauči od LumaOS i LiberNT

Istraživanje 30. decembra 2026. Pročitani repoi (najnoviji commit istog dana) i njihova dokumentacija. Predlozi L1-L10 usvojeni 30. decembra 2026 (*„Da, saglasan, upiši i zatvori”*) kao koraci 1442 do 1451 u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md).

Izvori:
- LumaOS: https://github.com/SimplyLuma/luma (README, LICENSE.md, docs/decisions ADR-052 do 065, docs/borrow, docs/hop, docs/translation.md, docs/design/context-menu-contract.md)
- LiberNT: https://github.com/LiberNT/LiberNT (README, AGENTS.md, CREDITS.md, docs/, subsystems/)

## 1. Ukratko

| | LumaOS | LiberNT |
|---|---|---|
| Šta je | Fedora + GNOME (Mutter/Shell sa ~400 zakrpa), sopstvene aplikacije, desktop + telefon | Fork ReactOS-a, slobodan NT sistem, cilj kompatibilnost sa Windows 11 |
| Arhitekture | x86_64 (beta instaler), ARM64 i telefoni u radu | amd64, arm64, riscv64, i386 (+ PowerPC) |
| Stanje | Beta, build 20261008.8 | Pre-release, "samo u VM-u ili na rezervnom računaru" |
| Licenca koda | Apache-2.0 (svoj kod) | GPL-3.0 celina, nasleđeni fajlovi većinom GPL-2.0-or-later |
| Licenca docs/medija | CC-BY-4.0 docs, CC-BY-SA-4.0 mediji | Logo i brending: sva prava zadržana; izmenjen build mora imati drugo ime |
| Spojivo sa Neo (GPLv3) | Da, Apache-2.0 kod sme u GPLv3 (u jednom smeru), uz NOTICE | Da, GPL-2.0-or-later i GPL-3.0 su spojivi; ime/logo ne |

## 2. LumaOS: šta je korisno

| # | Ideja u Lumi | Izvor | Kako bi to bilo u Neu |
|---|---|---|---|
| a | Prozor sakriven od snimanja (lozinka, kontrole snimača, telepromter ostaju na ekranu, ne ulaze u snimak) | ADR-053 | Uz GRAB/RECORD i Win+Shift+P/R: zastavica "Ne snimaj ovaj prozor" |
| b | Mod = zapečaćen paket: sve što menja je prijavljeno, uklanjanje je tačno, ništa ne ostaje razbacano | ADR-064 | Riznica, generacije (NixOS koraci), LIBS:/DEVS: modularnost |
| c | Jedan meni za ceo sistem (desni klik, meni prozora, dock, tekst) iz jednog ugovora | design/context-menu-contract.md | neo-ui.library + opšti GUI princip |
| d | "Continue": prozori, redosled i nesnimljen tekst prate te na drugi tvoj uređaj | ADR-055 | Nastavak koraka 697-699 (snimanje stanja), samo LAN |
| e | Deljeni klipbord među svojim uređajima, jedna kopija, ističe za 2 min, tajne se ne šalju | ADR-062 | LAN-only, bez naloga u oblaku |
| f | Tastatura i miš preko više računara (Glide), na libei / reis (Rust, MIT) | ADR-063 | Rust biblioteka se uklapa u Neo servise |
| g | Pozajmi prozor: program radi na jednom računaru, prozor na drugom | docs/borrow | Uz VNC/RDP (786) i Prozor u moj Neo (355) |
| h | Štednja baterije: pozadinski programi dobijaju manje kad su pokriveni | src/luma-energy | Uz budžet po programu (Sculpt) |
| i | Programi prežive promenu radnog okruženja | src/luma-hold | Promena izgleda bez gašenja programa |
| j | Odluke (ADR) sa "problem korisnika" i "kada ponovo razmotriti" | docs/decisions | Format za Neo odluke |

Nije za Neo:
- Ari asistent nudi ChatGPT i OpenRouter: protiv pravila "nema AI iz oblaka". Samo lokalni model (Qwen) se slaže sa Neo asistentom (668-672).
- Connect Sync ide preko Luma naloga i relej servera (Hub): Neo nikad ne traži onlajn nalog.
- Fedora/GNOME osnova, Qualcomm kernel grane za telefone: druga arhitektura od Nea.
- Android preko Waydroid-a: Neo to već ima u planu (Android soba).

## 3. LiberNT umesto ReactOS-a u kutiji (korak 1032, sada 1451)

| Pitanje | Nalaz |
|---|---|
| Šta donosi više od ReactOS-a | 64-bit prvo, UEFI (lepo radi u QEMU/KVM sa OVMF), novi NTFS, novi memorijski i keš menadžer, USB xHCI, WDDM grafika + Mesa, DXGI/D3D9-12/Vulkan, WoW64 (32-bit programi na 64-bit), na ARM-u FEX za x86 programe, Linux podsistem (lxcore, kao WSL1) |
| Koliko je Windows kompatibilnosti | Neizvesno i ograničeno: projekat ne objavljuje spisak programa koji rade; korisnički deo (DLL-ovi) je i dalje uglavnom deljen sa ReactOS-om i Wine-om (media/doc/WINESYNC.txt). Pre-release, upozorenje "samo u VM-u" |
| Zrelost | ~2,8k zvezdica, mali tim (4-6 održavalaca), istorija ReactOS-a (~109 000 commita) |
| Licenca | GPL-3.0 / GPL-2.0-or-later: može kao gost i čak se kod sme proučavati; ime LiberNT i logo ne smemo menjati ni stavljati na izmenjen build |
| Zanimljivo za Neo ARM | Drajveri za Raspberry Pi 5: RP1 Ethernet, CYW43455 Wi-Fi, VideoCore (GPL, Neo sme da uči, uz poštovanje licence) |
| Preporuka | LiberNT kao drugi gost u NT kutiji: "ReactOS (klasičan, 32-bit)" i "LiberNT (64-bit, eksperimentalno)". Za stvarne Windows programe glavni put ostaje Wine/Proton u Linux kutiji, jer je mnogo kompatibilniji od oba |

### Dva Windows gosta i Wine: prednosti i mane

| | ReactOS kutija | LiberNT kutija | Wine u Linux kutiji |
|---|---|---|---|
| Šta je | Slobodan NT klon, cilj Windows XP/2003 (danas i delovi Vista/7) | Fork ReactOS-a, cilj NT10/Windows 11 | Sloj koji prevodi Windows pozive na Linux, bez Windows jezgra |
| Prednosti | Zreo i stabilniji od LiberNT-a, 32-bit, dobar za stare programe i igre iz 1995-2005, mali (radi sa 256 MB RAM-a), dug rad zajednice (od 1998) | 64-bit prvo, UEFI (lako u QEMU/KVM sa OVMF), WoW64 za 32-bit programe, D3D9-12 i Vulkan, novi NTFS i USB xHCI, ARM64 sa FEX-om za x86 programe, bliži današnjim drajverima | Daleko najveća kompatibilnost sa programima i igrama (Proton za Steam), radi u prozoru Neo stola, bez celog drugog OS-a, brzo pokretanje |
| Mane | Slab za nove programe (64-bit, .NET novi, DirectX 10+), stari drajver model, manje stabilan na pravom hardveru | Pre-release ("samo u VM-u"), nema objavljenog spiska programa koji rade, mali tim, korisnički DLL-ovi i dalje uglavnom isti kao u ReactOS-u | Nije pravi Windows: nema Windows drajvera ni servisa jezgra, neki programi sa zaštitom (anti-cheat, DRM) ne rade |
| Kada ga Neo bira | Stari 32-bit program koji ne radi u Wine-u | Program koji traži 64-bit NT okruženje ili NT drajver, i za probu Windows 11 kompatibilnosti | Uvek prvo, za svaki `.exe` |
| Licenca | GPL-2.0-or-later (većina) | GPL-3.0, nasleđeno GPL-2.0-or-later; ime i logo zaštićeni | LGPL-2.1-or-later |

Dugme *Pokreni Windows program* (1451) ide redom: Wine → ReactOS (stari 32-bit) → LiberNT (64-bit), i pamti šta je radilo za taj program.

Dobre prakse iz LiberNT-a: svaki program ima `/selftest` (izlazni kod = broj grešaka), stroga clean-room pravila, iskreno pravilo o upotrebi AI (PR kaže šta je AI pisao i kako je testirano).

## 4. Srpski ugao

- LiberNT nasleđuje malo srpskih prevoda iz ReactOS-a (oko 9 .rc fajlova sa LANG_SERBIAN, samo 2 sr-SP). Neo može kroz upstream pravilo (787-788) da pošalje srpski (ćirilica i latinica) LiberNT-u i ReactOS-u, i da ga sam koristi u NT kutiji.
- Luma prevodi preko gettext-a, danas samo pl i pt_BR: srpski prevod za Lumu je isti posao i dobra promocija.
- Ime u meniju: "NT kutija" / "NT box", sa srpskim opisom "Prozori od juče i od sutra" (ReactOS i LiberNT).

## 5. Usvojeni koraci (1442 do 1451)

| Predlog | Šta | Verzija | Procena |
|---|---|---|---|
| 1442 (L1) | "Ne snimaj ovaj prozor" u GRAB/RECORD + u meniju prozora | 1.0 | 1,5 č-m |
| 1445 (L2) | Zapečaćeni paketi u Riznici: manifest efekata, tačno uklanjanje, prikaz "šta ovaj paket menja" | 1.1 | 4 č-m |
| 1443 (L3) | Jedan ugovor za meni u neo-ui.library (svi meniji isti) | 1.0 | 2 č-m |
| 1449 (L4) | Nastavi na drugom svom Neu (LAN, bez naloga) | 1.2 | 5 č-m |
| 1446 (L5) | Deljeni klipbord među svojim Neo uređajima, ističe za 2 min, tajne nikad | 1.1 | 2,5 č-m |
| 1450 (L6) | Jedan miš i tastatura za više računara (reis, Rust) | 1.2 | 4 č-m |
| 1447 (L7) | Štednja u pozadini za laptopove (uz budžet po programu) | 1.1 | 2 č-m |
| 1444 (L8) | `/SELFTEST` za Neo programe, rezultati u Testerskom stolu (691) | 1.0 | 1,5 č-m |
| 1451 (L9) | NT kutija: ReactOS + LiberNT kao dva gosta, izbor u meniju, Wine kao preporuka za programe | 1.2 (zamenjuje opis 1032) | +1,5 č-m na 1032 |
| 1448 (L10) | Srpski prevod upstream: LiberNT/ReactOS i Luma | 1.1 | 3 č-m |

Za krajnjeg korisnika i prilagođavanje (stalno pravilo): 1442 i 1446 dobijaju prekidač u Prefs; 1445 pokazuje običnim rečima šta paket menja; 1451 nudi jedno dugme "Pokreni Windows program" koje samo bira Wine ili NT kutiju.
