# Zadaci i temperatura: šta radi i koliko je toplo

[English](TASKS.md) · **Srpski** · Plan, 28. novembar 2026.

Dve male odluke koje sistem čine razumljivijim: program koji radi zove se **zadatak**, a Traka tiho pored sata pokazuje **temperaturu** procesora i grafičke kartice. Sve ovde je **[lite]**: samo softver, na običnim x86_64 i ARM računarima, Neo hardver nije potreban.

## Program koji radi je zadatak

U NBPOS-u program koji radi, ili sistemska usluga koja radi u pozadini, je **zadatak** (EN: *task*). Reč *proces* ostaje samo u tehničkom tekstu o jezgru i Linux kutiji, gde znači POSIX proces.

- **Domar** (EN: *Caretaker*), monitor sistema, prikazuje **zadatke**: ime, ikonu, na čemu je zasnovan, zauzeće procesora i memorije, mrežu (iz Brave) i ekran na kome je. Zatvori, Pauziraj i *Zašto ovo radi?* rade nad zadatkom.
- **Neo DOS** dobija `TASKS` (spisak sa brojevima) i `BREAK n` (zamoli zadatak *n* da stane, pa ga zaustavi), kao na Amigi. `STATUS` ostaje kao drugo ime za `TASKS`, za Amiga navike.
- **Merač** (pločica), **Brava** i **Pomoć** koriste istu reč.
- Jedan program može imati više zadataka (sam program i njegovi pomoćnici); Domar ih grupiše pod programom, da niko ne gleda spisak od četrdeset čudnih imena.

**Zašto „zadatak”:** to je reč koju AmigaOS koristi od 1985. za sve što pokreće jezgro Exec (Exec zadaci, komande `STATUS` i `BREAK`), obična je svakodnevna reč u oba jezika, a korisnici Windows-a je već znaju iz *Task Manager*-a (Upravljač zadacima). Inspirisano sa: AmigaOS Exec (Amiga, 1985), Windows Task Manager (Windows NT 4.0, 1996).

**Druge dve upotrebe reči ostaju odvojene:**
- *Radni prostori zadataka* u Lisa stilu iz specifikacije (svi dokumenti jednog posla zajedno) sada se zovu **Projekti** (EN: *Projects*), da bi „zadatak” u sistemskim ekranima značio samo program koji radi.
- Stavka za uraditi u DreamCatcher-u ili zadatak za razred u Školskoj klupi ostaju kartice; iz konteksta je jasno o čemu se radi, a sistemski ekrani ih nikad ne mešaju.

## Temperatura na Traci [lite]

Mali pokazatelj pored sata na Traci: termometar i jedan broj, na primer **54°**, toplije od procesora i grafičke kartice.

- **Tih po podrazumevanom:** siv kad je sve u redu, narandžast kad je procesor ili grafička kartica blizu svoje granice, crven kad je na granici. Bez zvuka i bez iskačućih prozora, osim ako deo dođe do tačke gde bi ga hardver usporio ili ugasio; tada jedno obaveštenje kaže šta je vruće i koji zadatak troši najviše struje.
- **Prelazak mišem** pokazuje procesor, grafičku karticu i najbrži ventilator, svaki sa svojom granicom, u Celzijusima ili Farenhajtima po podešavanju sistema.
- **Klik** otvara Domara na strani *Temperatura*: grafik poslednjeg sata za svaki senzor i zadaci koji su u tom satu najviše koristili procesor i grafiku.
- **Dijana** se hladi uvom kad je toplo (samo kad nivo Mirno dozvoljava animaciju, nikad uz smanjeno kretanje).
- **Uključeno ili isključeno:** uključeno u Pro režimu, isključeno u Lako režimu, jedan prekidač u Podešavanja › Traka. Na laptopu može da pokaže i temperaturu baterije.

**Odakle stižu brojevi:**
- U Linux kutiji (prvo): Linux `hwmon` drajveri i termalne zone. Na referentnom test PC-ju (AMD Ryzen Threadripper PRO 3945WX, Zen 2) procesor se čita preko `k10temp` (Tctl i svaki CCD); Intel Arc B580 preko `hwmon` senzora drajvera `xe` na novijim jezgrima; NVIDIA i AMD kartice preko svojih drajvera; Raspberry Pi 5 preko zone `cpu-thermal`; Intel procesori preko `coretemp`.
- U Tvrđavi (kasnije): ACPI termalne zone i registri samog procesora, preko male usluge za senzore, samo kad ih hardver ima.
- Računar bez senzora (neke virtuelne mašine) jednostavno nema pokazatelj.

**Inspirisano sa:** BeOS Deskbar (BeOS, 1998), gde su male „replike” pored sata pokazivale stanje sistema i klikom otvarale svoj program; RISC OS ikonska traka (RISC OS, 1987), gde je svaka ikona stanja na dnu ekrana i vrata njenog programa. Najbliže postojeće: GNOME i KDE apleti za senzore i alati drugih proizvođača na Windows-u i macOS-u (HWiNFO, iStat Menus). NBPOS to ugrađuje, drži tiho i vezuje za zadatke koji prave toplotu.

## Demo i video

Jedan demo za zadatke, temperaturu i Mapu: `docs/html/sr/demo/neo-zadaci-mapa.html` (EN: `docs/html/en/demo/neo-tasks-map.html`), i video od 0:40 snimljen iz njega, `docs/video/sr/NBPOS-zadaci-mapa-sr.mp4` (EN: `docs/video/en/NBPOS-tasks-map-en.mp4`), sa oznakom „plan, još nije kodirano”.

## Koraci kodiranja i procena

Posle koraka 205 ([WRITE-SEND-TALK.sr.md](WRITE-SEND-TALK.sr.md)):

| Korak | Posao |
| --- | --- |
| 206 | Reč *zadatak* u Tvrđavi i Neo DOS-u: `TASKS` (i `STATUS`), `BREAK n`; programi sa brojem, imenom i stanjem |
| 207 | Domar: zadaci grupisani po programu, procesor i memorija po zadatku, zatvori, pauziraj, *Zašto ovo radi?* |
| 208 | Usluga za senzore: `hwmon` i termalne zone u Linux kutiji, zatim ACPI termalne zone u Tvrđavi; jedan spisak senzora sa granicama |
| 209 | Pokazatelj na Traci: broj, boje, prelazak mišem, klik na stranu *Temperatura* u Domaru sa grafikom sata; Dijana se hladi; prekidač Lako/Pro |

Oko **4 čovek-meseca**: zadaci u Neo DOS-u i Tvrđavi 0,5, Domar 2, usluga za senzore 1, pokazatelj na Traci 0,5. Svaki korak sa testom pokretanja ili testom snimka ekrana, kao koraci za radnu površinu. Preimenovanje radnih prostora u Lisa stilu u Projekte je već u dokumentaciji.

Vidi i [FEATURES.sr.md](FEATURES.sr.md), [BEOS-HAIKU.sr.md](BEOS-HAIKU.sr.md), [RISC-OS.sr.md](RISC-OS.sr.md), [APP-NAMES.sr.md](APP-NAMES.sr.md).
