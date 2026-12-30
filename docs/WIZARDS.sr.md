# Čarobnjaci (Vodič) i zajedničke biblioteke u Neo Boing Platinum OS-u

17. decembar 2026. Vlasnik je usvojio sve na kartici (*„Da, sve”*, 17. decembar 2026): koraci **852 do 866** u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Samo dokumentacija, kod nije menjan. English: [WIZARDS.md](WIZARDS.md).

Pročitano: repo `RasVoja/Neo-OS-Beta-vibecoded` (main `7c06185`), docs/INSTALLER, MORPHOS (koraci 220, 776-778), ADVANCED (239-240 Lux portovi i *Watch me*), ROADMAP-1.0 (367, 737, 789-794), rasprava NEO-BOOPSI (PR #210) (odluka 2026-12-11: C sada uz 617-619, B posle Genode-a, D za 1.1 Application SDK), pravilo MODULARNOST (2026-12-16).

## 1. Šta su čarobnjaci bili, i šta je od toga i danas dobro

| Sistem | Godina | Šta je bilo pametno | Šta je bilo loše |
|---|---|---|---|
| **Amiga Installer** (Sylvan Technical Arts / Commodore, AmigaOS 2.1) | 1991 DevCon, isporučen 1992 | Tri nivoa korisnika (Novice, Average, Expert); **"Pretend to install"** (proba bez upisivanja); zapis (log) svega što je urađeno; jedan skriptni jezik za sve programe | Lisp sintaksa teška autorima; nema "nazad" i nema undo |
| **wizard.library + StormWizard** (HAAGE & PARTNER, Thomas Mittelsdorf) | 1996-1998 | GUI iz **resurs-fajla**, ne iz koda; automatski raspored u grupama, font-osetljivo; **Connection klasa** (veze bez koda); **automatski Locale katalozi** za prevod; radi iz svakog jezika (C, E, Pascal, Blitz BASIC); spoljne BOOPSI klase; editor sa WYSIWYG pregledom | Zatvoren kod, vezan za jednu firmu |
| **Wizards** (Microsoft Publisher PageWizards, pa Windows 95) | 1991, 1995 | Korak po korak, "Nazad / Dalje / Završi" | Ista pitanja i za eksperte; korisnik ne vidi šta se stvarno radi |
| **Assistants** (Mac OS 8 Setup Assistant; Mac OS X Setup i Migration Assistant) | 1997, 2001-2005 | Pitaju samo ono što sistem ne zna; Migration prenosi ceo stari računar | Zatvoreni, ne mogu da se skriptuju |
| **Odgovori unapred** (Windows unattend fajl; Debian preseed) | 1995+, 2000-te (za proveru) | Isti čarobnjak bez ijednog pitanja: za firme i škole | Fajlovi nečitljivi običnom korisniku |
| **"Script" dugme** (SQL Server Management Studio) | 2005 | Svaki dijalog pokaže komandu koju bi izvršio | Samo u jednom programu |

**Zaključak:** čarobnjak "za lamere" je onaj koji **krije** šta radi. Čarobnjak u Neo Zen stilu radi suprotno: **pita samo ono što ne zna, pokazuje plan rečenicama, može da se proba bez upisivanja, i na kraju pokaže Neo DOS skriptu** koju ekspert može da sačuva, izmeni i pokrene bez ijednog pitanja. Tako isti alat služi detetu, baki i administratoru škole.

## 2. Šta Neo već ima (da ne dupliramo)

| Već postoji | Gde | Veza sa čarobnjacima |
|---|---|---|
| Instaler: pet ekrana, plan rečenicama, undo zapis, `INSTALL PLAN` (proba) | koraci 229-232, INSTALLER | Ovo **jeste** Neo čarobnjak, samo zatvoren u jedan program |
| Arkadni Amiga čarobnjak, Atari kutija | korak 220, ATARI T8 | Drugi ručno pravljen čarobnjak |
| `REQUESTSTRING`, `REQUESTCHOICE` | koraci 776-777 | Gradivni blokovi za skripte |
| Lux portovi, `ADDRESS`, *Watch me* snimač | koraci 239-240 | Programi se već mogu voditi skriptom |
| "Pokaži mi" i interaktivni tutorijali | koraci 367, 737 (1.2) | Učenje, ne podešavanje |
| Prefs čvorišta, Zadatak, Automator/Shortcuts ideja | 789-794 | Tok rada |
| Neo BOOPSI (klase, notify, layout) | odluka C, uz 617-619 | Osnova za GUI čarobnjaka |
| `neo-ui.library`, `.neoui` opis prozora | odluka D, 1.1 Application SDK | = "gui.library" iz pitanja; wizard.library ideje idu **ovde** |
| `neo-rtg`, `neo-ahi`, `crunch`, `sensors`, `neo-3dgui/25dgui/3dsound`, predlozi `neo-print`, `neo-accel`, `neo-neural` | razni koraci i predlozi | Već imenovane biblioteke |

**Rupa:** nema zajedničkog **motora** za čarobnjake. Svaki (Instaler, Arkada, Wi-Fi, štampač, rezervna kopija) bi se pravio ručno, sa različitim ponašanjem.

## 3. Da li zajedničke biblioteke stvarno štede memoriju i olakšavaju rast?

Pošten odgovor: **memorija je danas najmanja korist, održavanje i rast su najveća.**

| Pitanje | Amiga 1985 | Danas (Neo na x86_64/ARM) |
|---|---|---|
| Štedi RAM? | Ogromno: 512 KB, jedna kopija `intuition.library` za sve | **Da, ali umereno.** Deli se samo kod (stranice samo za čitanje). Ako 20 programa nosi po 2-4 MB istog Neo Kit-a, deljenjem se uštedi 40-80 MB. Na 8 GB to je 1 %, na Raspberry Pi 5 sa 4 GB i na ostalim NBPOS ciljevima i dalje vredi |
| Štedi disk i ISO? | Da | **Da**, i manji je `neo-update.tar` |
| Ispravka stiže svuda? | Da | **Da, i to je najvažnije** za pravilo *nadogradnja u mestu*: popravka u `neo-ui.library` stiže u sve programe bez ponovnog izgrađivanja |
| Lakši razvoj? | Da (ROM Kernel Manuals) | **Da**, ako je API stabilan i verzionisan (`OpenLibrary(ime, verzija)`), sa C ABI slojem: Rust, C, Zig i Neo BASIC zovu isto |
| Modularnost, nove verzije? | Da (Picasso96 zamenio grafiku bez diranja programa) | **Da**: zamena implementacije (novi GPU drajver iza `neo-rtg`), dodaci trećih autora |
| Cena | Jedan bag ruši sve (nema zaštite) | **ABI se mora čuvati**; Rust nema stabilan ABI (treba `extern "C"` granica); "DLL pakao" ako nema verzija; na mikrokernelu (Tvrđava, Genode) biblioteka **ne sme** da drži zajedničko stanje: stanje je **servis**, biblioteka je tanak klijent |

**Kako to uklopiti sa odlukom od 11. decembra** (bez dupliranja): do Genode-a pišemo **"biblioteke po obliku"**: Rust crate sa javnim API-jem tačno onakvim kakav će biti u `.library` (imena funkcija, verzija, C granica), ali se još linkuje statički. Posle Genode-a (opcija B) isti crate postaje pravi `LIBS:neo-xxx.library` bez prepravke programa. Tako MODULARNOST važi odmah, a dinamički loader na Tvrđavi ne pišemo uzalud.

Predlog alata: `LIBSTAT` (Neo DOS) i stranica *Biblioteke* u Prefs pokazuju koja biblioteka, verzija, koliko je programa koristi i koliko memorije deli. Tako se korist **meri**, ne pretpostavlja. Inspired by: `Avail` i `Version` (AmigaDOS, 1985), Scout (Amiga, 1990-te, za proveru).

## 4. Predlog: Neo Vodič (čarobnjaci u Neo Zen stilu)

Nije nova aplikacija: **motor** (`neo-guide.library`) + **opis koraka** u fajlu (`.vodic`, čitljiv tekst), koji koriste postojeći programi: Instaler, Prefs, Arkada, Domar, Vremeplov, Pero/Pismo (nalog), štampač, Wi-Fi.

| # | Funkcija | Šta radi | GUI | Neo DOS | Inspired by (izvor, platforma, godina) | Srpski ugao |
|---|---|---|---|---|---|---|
| V1 | **Motor čarobnjaka** `neo-guide.library` | Jedan izgled i ponašanje za sve vodiče: koraci, Nazad/Dalje, provera unosa, ćir/lat uživo (layout iz Neo BOOPSI-ja) | U svakom programu meni **Alati › Vodiči…**; u Prefs čvorištu dugme *Vodi me* | `VODIC <ime>` (EN alias `WIZARD`) | Amiga Installer (Commodore, AmigaOS 2.1, 1992); Windows wizards (Microsoft, 1995) | Dijana vodi kroz korake; prvi vodiči na srpskom pa engleskom |
| V2 | **Tri nivoa, isti vodič** | *Vodi me* (korak po korak), *Pitaj samo bitno* (preskače podrazumevano), *Ekspert* (sve na jednoj strani kao forma) | Prekidač na vrhu vodiča; pamti se u `ENVARC:` | `VODIC wifi NIVO=EKSPERT` | Installer Novice/Average/Expert (1992) | Nivo "kao kod majstora": jedna strana, bez priče |
| V3 | **Proba bez upisivanja i plan rečenicama** | Svaki vodič pre kraja pokaže šta će uraditi ("Napraviću particiju Neo 200 GB") i može da se pusti kao proba | Dugme *Probaj* pored *Završi* | `VODIC … PROBA` (alias `PRETEND`) | Installer "Pretend to install" (1992); generalizuje naš `INSTALL PLAN` (231) | |
| V4 | **Pokaži kao skriptu + odgovori unapred** | Na kraju vodiča *Pokaži kao Neo DOS*: komande koje izvršava. Odgovori se snime u `.odgovori` fajl; isti vodič radi bez ijednog pitanja na 30 računara | Dugmad *Pokaži skriptu*, *Sačuvaj odgovore* | `VODIC … ODGOVORI=WORK:skola.odgovori` | Installer log (1992); Windows unattend (1995+); Debian preseed (za proveru); SQL Server "Script" dugme (2005) | Škola u Srbiji podesi učionicu jednim fajlom; nastavnik ne mora da zna komande |
| V5 | **Nevidljiv čarobnjak (pita samo ono što ne zna)** | Pre svakog koraka pita `neo-hw` i ENV; ako zna odgovor, preskače. Ako zna sve, vodič je samo potvrda | Prikazano sivo "Već znam: Wi-Fi kućni, srpska tastatura" | automatski | Mac OS X Setup Assistant (Apple, 2001); Migration Assistant (2005, za proveru) | Prepozna srpsku tastaturu i jezik iz Windowsa na istom disku |
| V6 | **Nastavi gde si stao + undo** | Vodič preživi restart (koristi snimanje stanja 697) i ima undo zapis kao Instaler | Pri startu: "Nastavi vodič za štampač?" | `VODIC NASTAVI`, `VODIC VRATI` | Naš Instaler (232), Time Machine (Mac, 2007) | |
| V7 | **Napravi vodič od onoga što sam uradio** | *Watch me* (240) snimi korake; jednim klikom postane `.vodic` za drugog: za baku, za razred | U *Watch me*: *Sačuvaj kao vodič* | `VODIC NAPRAVI FROM=snimak` | Installer skripte (1992); Automator (Mac, 2005) | Unuk napravi vodič "Kako da pošalješ sliku" za baku, Dijana ga čita na srpskom |

Za programere (iz wizard.library, **upisati u postojeću opciju D / 1.1 Application SDK, bez novog koraka**):

| wizard.library imala | Neo danas | Šta dodati u D |
|---|---|---|
| GUI iz resurs-fajla | `.neoui` (D) | ništa novo |
| Automatski raspored, font-osetljivo | layout (C, uz 617-619) | ništa novo |
| Connection klasa (veze bez koda) | notify (C) | ništa novo |
| **Automatski Locale katalozi iz GUI fajla** | nema | Da: iz `.neoui` i `.vodic` sami nastaju katalozi SR lat/ćir + EN za Language SDK |
| **Editor sa WYSIWYG pregledom** | nema | Da: prozor-editor u postojećem programu (predlog: Neo BASIC IDE ili DreamCatcher), ne nova aplikacija |
| Radi iz svakog jezika | C ABI (D) | Neo BASIC prvi, pa C/Rust/Zig |
| Asinhroni dijalozi | K38 rad u pozadini (619) | ništa novo |

## 5. Predlog biblioteka (mapiranje tvoje liste na postojeće)

| Tvoj predlog | Neo ime | Već postoji? | Šta je novo | Inspired by |
|---|---|---|---|---|
| gui.library | `neo-ui.library` | **Da** (D, 1.1) | ništa, samo dodaci iz tabele gore | MUI (1993), wizard.library (1996) |
| theme.library | `neo-look.library` | Delimično (izgledi, efekti, Theme SDK 1.1) | Jedan API: boje, zvuci teme, stanar (Dijana), progress bar, efekti po GPU klasi; Theme SDK nad njom | MUI Prefs (1993), Kaleidoscope (Mac, 1997) |
| neodos.library | `neo-dos.library` | Ne | Argumenti po šablonu (`ReadArgs`), dodele (`ASSIGN`), putanje, `#?`; svaki program dobija Neo DOS parser i iste greške | `dos.library` (AmigaOS 1.0, 1985; `ReadArgs` 2.0, 1990) |
| neobasic.library | `neo-basic.library` | Ne (Neo BASIC je program) | Ugrađeni interpreter: svaki program može da ima makroe u Neo BASIC-u | `rexxsyslib.library` (ARexx, 1987); VBA (Microsoft, 1993) |
| hardware.library | `neo-hw.library` | Delimično: `HWCHECK` (229), `sensors.library` (778), predlog 832 *Ko radi šta* | Jedan spisak uređaja sa promenama uživo (priključen USB, Wi-Fi); `sensors` i 832 postaju njeni delovi, ne duplikati | `expansion.library` (Amiga, 1985); IOKit (Mac OS X, 2001); udev (Linux, 2003) |
| vodiči | `neo-guide.library` | Ne | V1-V7 | Installer (1992) |
| funkcije programa kao pozivi | `neo-lux.library` | Delimično: Lux portovi (239), Shortcuts ideja (794) | Program **izjavi** svoje akcije (ime, parametri, SR+EN opis); Neo DOS, Neo BASIC, Vodič i Zadatak ih zovu isto | ARexx portovi (1987); App Intents (Apple, 2022) |
| jezik | `neo-locale.library` | Delimično (372-374, Language SDK 1.1) | Katalozi, ćir/lat, padeži, datumi; ovde završavaju katalozi iz `.neoui`/`.vodic` | `locale.library` (AmigaOS 2.1, 1992) |

Pravila za sve: ime `neo-*.library`, Amiga ime kao alias; otvaranje sa verzijom; C granica; zajedničko stanje kao servis; do Genode-a "biblioteke po obliku" (statički), posle prave; svaka biblioteka ima SR+EN dokumentaciju, primer u Neo BASIC-u i stavku u Prefs › Biblioteke.

## 6. Gruba procena (č-m, ista skala kao roadmap)

| Stavka | Verzija (predlog) | č-m |
|---|---|---|
| V1-V4 motor + tri nivoa + proba + skripta/odgovori, prepakovati Instaler na motor | 1.0 (uz Instaler) | ~3 |
| V5-V7 nevidljiv, nastavak/undo, vodič iz *Watch me* | 1.1 | ~2,5 |
| `neo-dos`, `neo-hw` (oblik biblioteke, spajanje sa 229/778) | 1.0 kraj | ~2,5 |
| `neo-look`, `neo-locale`, `neo-lux` (API iznad postojećeg) | 1.1 (uz Theme/Language/Application SDK) | ~4 |
| `neo-basic.library` (ugrađeni interpreter) | 1.1 | ~2 |
| Katalozi iz `.neoui` + prozor-editor (dodatak opciji D) | 1.1 | ~2 |
| `LIBSTAT` + Prefs › Biblioteke merenje | 1.0 | ~0,5 |
| **Ukupno** | | **~16,5** |

Kod: 852 do 866 urađeni 17. decembra 2026 (VODIC, HW, LOOK, LOCALE, LUX, BASIC, VODIC CATALOG; `user/neo-look/`, `user/neo-locale/`, `user/neo-lux/`, `user/neo-basic/`, `user/neo-guide/`, `user/neo-dos/`, `user/neo-hw/`); uređivač prozora iz 866 čeka Neo BASIC IDE.

Koraci: V1 = 852, V2 = 853, V3 = 854, V4 = 855, V5 = 856, V6 = 857, V7 = 858, `neo-dos` = 859, `neo-hw` = 860, `LIBSTAT` = 861, `neo-look` = 862, `neo-locale` = 863, `neo-lux` = 864, `neo-basic` = 865, katalozi i editor prozora = 866. Tabela veličina u ROADMAP-1.0 je dopunjena. Od 18. decembra 2026 su 865 i 866 u 1.0, sa celim Neo BASIC-om (1.0 = 10 č-m, 1.1 = 6,5 č-m).
