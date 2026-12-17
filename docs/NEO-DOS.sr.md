# Neo DOS naredbe: šta radi danas i šta dolazi iz AmigaDOS-a i MorphOS-a

[English](NEO-DOS.md) · **Srpski** · Plan, 28. novembar 2026.

Neo DOS je komandna linija NBPOS-a, u duhu AmigaDOS-a: cele reči, argumenti sa imenima, greške običnim jezikom. Sve ovde je **[lite]**: samo softver, na običnim x86_64 i ARM računarima.

## U ISO-u danas

`DIR` sa šablonima `*` i `?`, `TYPE`, `MORE`, `EDIT`, `COPY`, `MOVE`, `DELETE`, `RENAME`, `TOUCH`, `TREE`, `FIND`, `SEARCH`, `HEAD`, `TAIL`, `SORT`, `UNIQ`, `TAC`, `NUMBER`, `WC`, `CMP`, `HEXDUMP`, `REPLACE`, `CALC`, `ECHO` sa `>` i `>>`, `EXECUTE` skripte sa komentarima (red koji počinje sa `;`, ili `;` posle razmaka do kraja reda, ali ne unutar navodnika; 11. dec 2026, po uzoru na AmigaDOS skripte, Amiga, 1985) i `IF [NOT] EXISTS`, `FOR ... IN ... DO`, `REPEAT`, `WAIT`, `SET`, `SETENV`, `GETENV`, `UNSETENV`, `ENV`, `ENVARC`, `ALIAS`, `PROMPT`, `HISTORY` i `!!`, `SAVECFG` u `s/user-startup`, `RUN`, `CD`, `INFO`, `DATE`, `TIME`, `BOOTLOG` (i `BOOT.LOG`), `USB`, `PCI`, `CPU`, `MEM` (ili `AVAIL`), `TASKS` (ili `STATUS`), `VERSION` (ili `VER`), `GURU`, `HELP`, `ENDCLI`, i skrivene naredbe iz [Skrivene škrinje](EASTER-EGGS.sr.md) (`BOING`, `KOAN`, `HAIKU`, `PLAN9`, `ULLA`, `KNIGHT`). Izvorni kod: `user/neodos/src/main.rs`.

Od koraka 131 do 133 (29. novembar 2026, posle prvog izveštaja sa Threadripper računara): pogrešno otkucana komanda dobija *Did you mean* (`BOOTLG` nalazi `BOOTLOG`, `BOOT.LOG` ga pokreće). *Inspirisano: „did you mean“ u git-u (2008) i ispravka slova u zsh-u (1990).* `MEM` ili `AVAIL` pokazuje memoriju: slobodnu, zauzetu i ukupnu. *Inspirisano: AVAIL u AmigaDOS-u (Amiga, 1985) i MEM u MS-DOS-u (PC, 1986).* `TASKS`, `STATUS` ili `PS` pokazuje šta radi: broj, ime, stanje, program ili jezgro. *Inspirisano: STATUS u AmigaDOS-u (Amiga, 1985) i ps (Unix, 1973).* Neo DOS kreće na `BOOT:`, slici za pokretanje koja je samo za čitanje; običan `WRITE test.txt tekst` tu sada ide na `DH0:` i to kaže, a upis na `BOOT:` objašnjava kako se piše na disk. `HELP` se prelama po celim rečima na 80 kolona.

Od koraka 148 i 442 (3. decembar 2026): `LOOKMENU` (i `LOOKS`, `IZGLED`) je izbor izgleda: 1 Neo Silver, 2 ICE Look, 3 ICE 8, 4 Roots, čuva se u `ENVARC:look`; `A` pita na svakom startu (`ENVARC:lookmenu on`), `N` nikad. *Inspirisano: meni sesije na Linux ekranima za prijavu (GDM, LightDM, 2000-te), Early Startup Control (AmigaOS Kickstart 2.0, 1990).* `AVAIL` počinje tabelom **VRAM** (današnji CHIP), **RAM** (FAST) i **DISK** u MiB; `AVAIL VRAM`, `FAST` ili `DISK` pokazuje jedan red, `AVAIL FUN` dodaje šalu. VRAM je deo grafičke kartice koji pokazuje PCI magistrala, dok Neo RTG ne dobije drajver. *Inspirisano: AmigaDOS AVAIL sa CHIP i FAST (Commodore, 1985).*

Od koraka 134 do 136 (29. novembar 2026): **`ENV:` i `ENVARC:`**. `ENV:` su podešavanja u memoriji (ista tabela kao `SET` i `$ime`); `ENVARC:` je sačuvana kopija na disku (`DH0:envarc/`), i pri svakom pokretanju Neo DOS je učitava u `ENV:` („ENV: has 2 settings from ENVARC:“). `SETENV boja plava` menja samo `ENV:`, nestaje pri ponovnom pokretanju (Amigino *Use*); `SETENV SAVE boja plava` upisuje oba (Amigino *Save*); samo `SETENV SAVE` čuva sve iz `ENV:`; `GETENV boja` pokazuje jedno, `ENV` nabraja `ENV:`, `ENVARC` nabraja sačuvanu kopiju, `UNSETENV [SAVE] boja` uklanja jedno. `ENVARC:` je **zaštićen**: `DELETE`, `RENAME` i `MOVE` ga odbijaju („ENVARC: keeps your saved settings and is protected“), šablon kao `DELETE DH0:envarc/*` ga ne dira, i samo `DELETE <fajl> FORCE` ili `UNSETENV SAVE <ime>` uklanjaju podešavanje. To je prvi deo X17 ([ADVANCED.sr.md](ADVANCED.sr.md)); verzije, folderi po programu i Vremeplov dolaze kasnije. *Inspirisano sa: `ENV:` i `ENVARC:` sa Use i Save u AmigaOS-u (Amiga, 1990).*

Od koraka 137 (29. novembar 2026): **`VER` kazuje verziju sistema**, za testere i za sve: `VER` pokazuje `Neo Boing Platinum OS Lite 0.1-dev (test build 2026-11-29, 4bd0ed0, x86_64)` (izdanje, datum i commit iz kog je napravljeno, procesor), `Kernel: Fortress 0.1.0` i Neo DOS; `VER display` pokazuje verziju jednog programa (`display 0.6 (29.11.2026)`), pročitanu iz niza `$VER:` u njegovom fajlu, kao na Amigi; `VER ALL` nabraja sve programe na `BOOT:`. Prijava greške sa redovima iz `VER` tačno kaže koji je to build. *Inspirisano sa: `VERSION` i niz `$VER:` u AmigaOS-u (Amiga, 1985 i 1990).*

Od koraka 520 do 525 (2. decembar 2026): **`TEMP:` i snimač ekrana**. `TEMP:` (ili `T:`) je `RAM:t/`: prazan posle svakog restarta, fajlovi stariji od `TEMPHOURS` (24) sati se sami brišu, `TEMP` kaže šta je u njemu, `TEMP CLEAN` ga prazni. `GRAB [DH0]` pravi sliku ekrana, `RECORD <sekunde> [slika u sekundi] [DH0]` ga snima dok radiš, `RECORD STOP` završava. Detalji: [SCREEN-RECORDER.sr.md](SCREEN-RECORDER.sr.md). *Inspirisano: `T:` u AmigaOS-u (Amiga, 1985) i Grabbit (Amiga, 1987).*

Od drugog izveštaja sa Threadripper-a (29. novembar 2026): `VER Neo DOS`, `VER neodos` i `VER Terminal:` rade (imena se porede bez razmaka, crtica i veličine slova, a dvotačka na kraju nije disk, pa je `VER ALL:` isto što i `VER ALL`); svaki program na `BOOT:` sada ima niz `$VER:`. `SETENV` uvek odgovara (`boja = plava in ENV: until restart`, `Saved boja=plava to ENVARC:`, `2 settings of ENV: saved to ENVARC:.`), a `SET ENV boja plava` pita *Did you mean: SETENV boja plava?*. `BOOTLOG` bez ičega pokazuje ceo zapis (terminal se pomera), `BOOTLOG 2` jednu stranu od 20 redova. `TASKS` počinje sa `7 tasks: 4 programs, 3 in the kernel` i više ne broji svoj naslov kao uređaj; i Merač ih zove *Zadaci*. `MEM` dodaje ukupno u GB i udeo u upotrebi: `RAM 65348 32 65380 (63.8 GB total, 0% in use)`.

Od 3. decembra 2026 (korak 495): **`PROFILE`** (ili `CPUID`, `FEATURES`) pokazuje kom CPU profilu procesor odgovara (Bazni AMD64, Srednji ili Zen 2 / Intel 10. gen.), svaku FPU/vektorsku i MMU mogućnost, i rezervu za svaku koje nema; boot log ima ista tri CPU reda. Vidi [CPU-PROFILES.sr.md](CPU-PROFILES.sr.md). *Inspirisano: lscpu (Linux, 2005), CPU-Z (Windows, 2001), SysInfo (Amiga, 1990-te).*

Od 2. decembra 2026: **Grim Reaper i `GURU`**. Kad sistem mora da zaustavi program (čitao je memoriju koju ne sme, delio nulom, skočio u prazno), Neo DOS nastavlja i pokazuje miran okvir: koji program, zašto, gde i njegov **Guru Meditation** broj, `#0000000E.0000004D` (prva polovina kaže šta je pošlo naopako: izuzetak procesora na x86_64, klasu izuzetka na ARM-u; druga nižu polovinu adrese). `GURU` ponovo pokazuje poslednji izveštaj, uz broj programa zaustavljenih od pokretanja; `GURU AGAIN` ponovo pokreće taj program (*Restart* iz AmigaOS 4 prozora); prosto nastaviš da kucaš, to je *Continue*; `GURU OFF` sledeće svodi na jedan red, a `GURU ON` vraća okvir (može i `REAPER`). Bez crvene, bez treptanja, ništa ne treba sklanjati klikom. Ako samo jezgro stane, ekran se završava uokvirenim *Software Failure* okvirom i brojem kome je postavljen bit 31, Amigin znak slepe ulice. Prozor na stolu dolazi u koracima 490 do 494 ([AMIGA.sr.md](AMIGA.sr.md) A11). *Inspirisano: Guru Meditation (AmigaOS 1.x, Commodore, 1985), Grim Reaper prozor za pad (AmigaOS 4.0, Hyperion Entertainment, 2006).*


Od koraka 142 (3. decembar 2026): **`TOUR`** otvara Dijanin obilazak „Prvi koraci” na radnom stolu; sam se otvara pri prvom paljenju. `TOUR DONE` (ili `OFF`) ga sklanja sa starta (`tour=done` u `ENVARC:`, kuca ga radni sto kad pritisneš Preskoči ili Gotovo), `TOUR AGAIN` (ili `ON`) ga vraća. *Inspirisano: Guided Tour diskovi (Macintosh, 1984).*

Od koraka 146 (3. decembar 2026): **`SOUND`** (ili `AUDIO`) pokazuje zvučnu karticu (HD Audio kontroler), njene kodeke i put do izlaza koji je jezgro našlo (line out, zvučnik ili slušalice); `SOUND TEST` pušta Neo zvonce, A pa E. *Inspirisano: AHI (Amiga, 1996), aplay -l (ALSA, 1998).*

Od RAD: nivoa 3 (3. decembar 2026): **`RAD:` preživljava `RESTART`** i svaki drugi restart koji Neo sam pokrene (ne gašenje). Na PC-ju bez Neo diska `SETENV SAVE` čuva podešavanje i u `RAD:envarc/`, pa se ono vraća posle restarta (`ENVARC: 1 setting came back from RAD: (kept over the restart)`); `RAD:s/startup-sequence`, ako postoji, pokreće se na startu posle onog sa DH0:. Vidi [RAD.sr.md](RAD.sr.md). *Inspirisano: RAD:, RAM disk koji se oporavlja (Amiga, AmigaOS 1.3, 1988).*

Od 10. decembra 2026 (korak 616) `RESTART` je **topli** na x86_64: Neo skoči nazad u sebe bez BIOS-a (kexec), pa memorija i `RAD:` ostaju i na PC-jevima čiji firmver briše memoriju (ECC ploče). **`RESTART FULL`** (ili `RESTART BIOS`) restartuje kroz BIOS, kao *Ponovo (BIOS)* u Neo meniju. Kad je DH0: Neo disk, Neo DOS pri završetku upiše i `RAD:` u `DH0:radkeep/` i vrati ga pri startu ako je `RAD:` došao prazan. Vidi [RAD.sr.md](RAD.sr.md). *Inspirisano: kexec (Linux, 2005).*

Od 12. decembra 2026 (koraci 697 do 699, 691): **`RESTART` i tri prsta prvo snimaju stanje** (drže se 2 s; ENV: promenljive, aliasi, prompt, volumen, poslednji otkucani redovi i otvoreni programi idu u `DH0:state/`, pa reset OS-a; sledeći start kaže *Nastavljaš gde si stao*). **`STATE`** pokazuje snimke, `STATE SAVE` pravi jedan sada, `STATE FORGET` počinje čisto, `STATE AUTO <minuta>|OFF` podešava automatski snimak (podrazumevano 5 minuta: *u slučaju nestanka struje ste 5 minuta nazad gde ste stali*). Laku noć i `ENDCLI` su čist kraj. Tvrdi reset je `RESTART FULL` ili levi Shift + desni Shift + Esc, u Naprednim podešavanjima. **`PREFS`**, `PREFS ADVANCED`, `PREFS FIND <reč>` izlistavaju podešavanja; **`TESTER`** je Testerski sto. *Inspirisano: Resume (Mac OS X Lion, 2011), Word AutoRecover (1997), Amiga fioka Prefs (1990), Ubuntu Apport (2007).*

Od koraka 373 (3. decembar 2026): **Neo DOS govori jezikom radnog stola.** Uz `SETENV lang sr` (ili dugme jezika u Traci, korak 615) `HELP` i svakodnevni odgovori su na srpskom: `nema.txt: nema takvog fajla`, `Upisano 6 bajtova u ram:a.txt`, `Doviđenja.`; uz `cyr` isto na ćirilici (`нема таквог фајла`), napravljeno od latinice reč po reč, dok naredbe, volumeni, fajlovi i tasteri ostaju kakvi jesu (`DIR`, `DH0:`, `Home`). `en` i `both` ostaju na engleskom (red u terminalu ima mesta za jedan jezik). Još nije na srpskom: ređe poruke i reči samih programa. *Inspirisano: Locale i njegovi katalozi (AmigaOS 2.1, 1992), `LANG` u Unix ljuskama (POSIX, 1988).*
Od koraka 245 do 247 (17. decembar 2026): **skripte na AmigaDOS način.** `COPY ?` (svaka naredba sa `?`) ispisuje svoj šablon, `COPY FROM/A,TO/A`. Obrasci znaju `#?`, `~(...)`, `[a-z]`, `[~a-z]`, `%` (ništa) i `'` (sledeći znak kao takav), u neo-dos.library. `ASSIGN WORK: DH0:work/` pravi tvoje ime, `ASSIGN WORK: RAM: ADD` stavlja drugo mesto pod isto ime (pobeđuje prvo mesto gde fajl postoji), `PREPEND` ga stavlja prvo, `DEFER` proverava mesto tek pri upotrebi, `ASSIGN WORK: REMOVE` ga uklanja, `ASSIGN SAVE` ih čuva u `ENVARC:assigns` i vraćaju se pri svakom startu; sistemska imena (`C:`, `LIBS:` ...) se ne mogu uzeti. U `EXECUTE` skriptama: `ASK "Dalje?"` (da daje WARN, 5), `IF WARN|ERROR|FAIL`, `IF [NOT] EXISTS <fajl>` i `IF <a> = <b>` kao blokovi sa `ELSE` i `ENDIF`, `SKIP <oznaka> [BACK]` do `LAB <oznaka>`, `FAILAT <n>` zaustavlja skriptu kad povratni kod dostigne n, `QUIT [<rc>]`. Fajl ili naredba koje nema daju 20 (FAIL); `RC` pokazuje poslednji kod. *Inspirisano: skripte AmigaDOS-a 1.3 do 3.1, šabloni ReadArgs i ASSIGN ADD/PATH/DEFER (Commodore, 1985 do 1994).* Nije urađeno: sinonimi ključnih reči iz jezičkih paketa (traže kataloge koraka 863 za svaku naredbu).
Od koraka 248 (17. decembar 2026): **`CHARSETCONVERT`** pretvara stare tekstove u UTF-8 i nazad: `CHARSETCONVERT AUTO UTF8 DH0:staro.txt DH0:novo.txt` pogađa skup (CP1250, CP1251, ISO-8859-2, ISO-8859-5, CP852, CP855, YUSCII), `CHARSETCONVERT CP1251 UTF8 <fajl>` ga pokazuje na ekranu, `CHARSETCONVERT GUESS <fajl>` samo pogađa, `CHARSETCONVERT LIST` daje skupove i njihova imena; znaci za koje ciljni skup nema mesta postaju `?` i broje se. Tabele su u neo-locale.library (deo charset, sa testovima na hostu). *Inspirisano: CharsetConvert (MorphOS), iconv (Unix), YUSCII (JUS I.B1.002, Jugoslavija, 1980-e).* `CHANGETASKPRI` nije urađen: raspored zadataka u Neu još nema prioritete.

## Plan: iz AmigaDOS-a

Zasluge navodimo što poštenije možemo; gde detalj originala još treba proveriti, red to i kaže.

| # | Naredba u Neo DOS-u | Šta radi | Inspirisano sa (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| D1 | **`ASSIGN` sa svim opcijama** | `ASSIGN POSAO: HOME:Firma/2026` pravi logičko ime; `ADD` dodaje još jedan folder iza imena (`ASSIGN FONTS: HOME:MojiFontovi ADD`), `PREPEND` ga stavlja ispred, `REMOVE` ga skida, `DEFER` razrešava ime tek kad se prvi put upotrebi, `PATH` čuva putanju i traži je svaki put. Neo dodatak: `ASSIGN SAVE` i `ASSIGN LOAD` čuvaju i vraćaju ceo skup imena. Ovo je Neo DOS lice unije montiranja iz [PLAN9.sr.md](PLAN9.sr.md) | AmigaDOS `ASSIGN` (AmigaOS 1.0, 1985); `ADD`, `REMOVE`, `DEFER` i `PATH` (AmigaOS 2.0, 1990); `PREPEND` (detalj treba proveriti) | Unix simboličke veze i `mount --bind`, Windows `SUBST` (MS-DOS 3.1, 1985) |
| D2 | **Šabloni: `NAREDBA ?`** | Svaka naredba opisuje svoje argumente jednim šablonom (`FROM/M/A,TO/A,ALL/S`); `COPY ?` ga prikaže i onda pita za svaki argument; `HELP COPY` to kaže rečima. Jezički paketi dodaju sinonime za ključne reči, pa radi i `KOPIRAJ OD ... DO ...` | AmigaDOS šabloni (1985), koje za svaku naredbu čita `ReadArgs` (AmigaOS 2.0, 1990) | pomoć za parametre u PowerShell-u, `--help` u GNU alatima |
| D3 | **Šabloni sa `#?`** | `COPY DH0:Docs/#? RAM:`, `CD SYS:Li#?`, `DELETE #?.bak`, `DIR ~(#?.info)` za „sve osim”. `*` i `?` rade i dalje kao danas | AmigaDOS šabloni (AmigaOS 1.0, 1985) | Unix glob šabloni, Windows džokeri |
| D4 | **`CHARSETCONVERT`** | `CHARSETCONVERT stari.txt FROM CP1250 TO UTF-8`: pretvara tekst između UTF-8 i starijih kodnih strana, i srpskih (CP1250, CP1251, ISO 8859-2, ISO 8859-5, YUSCII); `FROM ?` pogodi kodnu stranu i kaže koliko je siguran | alati za konverziju kodnih strana na AmigaOS 4 i MorphOS-u (detalj treba proveriti); Unix `iconv` (1990-te) | `recode`, meni *Encoding* u Notepad++ |
| D5 | **`ASK` sa `IF WARN`, `ELSE`, `ENDIF`** | Interaktivne skripte: `ASK "Da kopiram i slike?"` odgovara da ili ne, a `IF WARN ... ELSE ... ENDIF` postupa po tome; uz to `SKIP` i `LAB` za skokove i `FAILAT` za to koliko greška sme da bude teška pre nego što skripta stane. Današnji `IF EXISTS` u jednom redu ostaje | AmigaDOS `ASK`, `IF`, `ELSE`, `ENDIF`, `SKIP`, `LAB`, `FAILAT` (AmigaOS 1.0, 1985) | Windows batch `CHOICE` i `IF ERRORLEVEL` (MS-DOS 6, 1993), `read` u ljusci |
| D6 | **`CHANGETASKPRI`** | `CHANGETASKPRI 2 TASK Pero` podiže ili spušta prioritet zadatka iz terminala (-5 do +5 za korisnika, više uz dozvolu Brave); isto što i klizač u Domaru ([TASKS.sr.md](TASKS.sr.md)) | AmigaDOS `CHANGETASKPRI` (AmigaOS 1.0, 1985) | Unix `nice` i `renice` |

## Plan: iz MorphOS-a

| # | Naredba u Neo DOS-u | Šta radi | Inspirisano sa (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| D7 | **`MOUNT SSH:`, `SMB:`, `P9:`** | `MOUNT SSH: korisnik@server`, `MOUNT SMB: //nas/slike AS SLIKE:`, `MOUNT P9: pi.local AS PI:`: mrežni folder postaje volumen sa imenom, isti onaj koji Ormar Pro prikazuje kao ikonu diska. Ključevi i lozinke iz Ključara; Brava navodi vezu. Neo DOS lice za `SSH:` ([LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md) K2) i Neo mrežni disk ([ADVANCED.sr.md](ADVANCED.sr.md) X10) | MorphOS fajl sistemi za SSH i SMB (2010-te; imena i godine treba proveriti); smbfs za AmigaOS (Olaf Bartel, 2000-te, detalj treba proveriti) | sshfs (2004), `mount -t cifs`, Windows `NET USE` |
| D8 | **`MIRROR`** | `MIRROR HOME:Slike TO NAS:Slike` čini jedno stablo foldera istim kao drugo, kopirajući samo ono što se promenilo. Uvek prvo pokaže plan (*kopiraj 12 fajlova, obriši 3*) i pita; `DELETE` je isključen dok ga ne zatražiš | MorphOS alati u stilu MirrorCopy (detalj treba proveriti); `rsync` (1996) | Windows `robocopy /MIR` (1990-te), FreeFileSync |
| D9 | **`AUTOMATE`** | Upravlja otvorenim programom iz skripte: `AUTOMATE PERO OPEN "HOME:Izveštaj"`, `AUTOMATE PISMO CLICK "Pošalji"`. Neo programi odgovaraju preko svog Lux porta ([ADVANCED.sr.md](ADVANCED.sr.md) X7); programi iz Linux kutije preko stabla pristupačnosti (AT-SPI2). Brava pita prvi put | MorphOS alati za automatizaciju (detalj treba proveriti); ARexx (Amiga, 1987) | macOS Automator (2005) i AppleScript, AutoHotkey (2003) |
| D10 | **`NTP`** | `NTP` odmah podesi sat sa mreže; `NTP AUTO` ga drži tačnim. Uz to vremenska zona za `DATE` i `TIME`, koji danas pokazuju UTC | MorphOS alati za mrežni sat (detalj treba proveriti); Amiga SNTP alati; NTP (Dejvid L. Mils, 1985) | `chrony`, Windows Time servis |
| D11 | **`PING`, `ROUTE`, `TRACE`** | Provera mreže običnim rečima: `PING pi.local` (sa vremenom u ms i *nema odgovora* rečima), `ROUTE` za put iz ovog računara, `TRACE neo.example` za svaki skok na putu | mrežne naredbe Amiga TCP stekova (AmiTCP, 1990-te) i MorphOS mrežnog steka (detalj treba proveriti); `ping` (Majk Mus, 1983), `traceroute` (Van Džejkobson, 1987) | Windows `ping`, `route`, `tracert` |
| D12 | **`HASH`** | `HASH neo.iso SHA256` ispisuje zbir; `HASH CHECK SHA256SUMS` proverava svaki fajl sa spiska i kaže rečima *ispravan* ili *izmenjen*; tester proverava ISO stik u samom Neu | `OFHash` (MorphOS 3.20, 2026) | `sha256sum` (GNU coreutils, 2002) |
| D13 | **`TIMEIT`** | Pokreće komandu i kaže koliko je trajala | `Time` (MorphOS 2.3) | `time` (Unix, 1970-e) |
| D14 | **`NEWER`** | `IF NEWER a b`: da li je jedan fajl noviji, po datumu ili po `$VER` | `Newer` (MorphOS 3.6) | |
| D15 | **`PATHPART`** | Deli i spaja imena fajlova u skriptama | `PathPart` (MorphOS 3.2) | |
| D16 | **`TEE`** | `TEE RAM:log.txt BOOTLOG` pokazuje izlaz i piše ga u fajl | `Clone` (MorphOS 3.4) | `tee` (Unix, 1970-e) |
| D17 | **`REQUESTSTRING`, `REQUESTCHOICE`** | Skripta pita za tekst ili izbor u malom prozoru, odgovor ide u `ENV:` | MorphOS 3.20 | AmigaOS 3.x |
| D18 | **`WAITFOR`** | Čeka disk, mrežu ili program, sa vremenskim ograničenjem | `WaitForLib`, `WaitForNotification` (MorphOS 3.4, 3.10) | |
| D19 | **`BATTERY`, `NETSTAT`, `QUOTE`** | Baterija rečima; mrežne veze po programu; navodnici za ljusku, URL i JSON | MorphOS 3.0, 3.2, 3.16 | |

## Demo i video

Kartica *Skripta* u `docs/html/sr/demo/neo-napredno.html` (EN: `neo-advanced.html`) kuca `ASSIGN`, `#?`, `ASK` i `AUTOMATE` u Neo DOS-u; i u videu `docs/video/sr/NBPOS-napredno-sr.mp4` (EN: `NBPOS-advanced-en.mp4`), sa oznakom „plan, još nije kodirano”.

## Koraci kodiranja i procena

Posle koraka 244 ([ADVANCED.sr.md](ADVANCED.sr.md)):

| Korak | Posao |
| --- | --- |
| 245 | Šabloni `#?` i `~(...)` pored `*` i `?`; jedan šablon argumenata po naredbi, `NAREDBA ?`, sinonimi ključnih reči iz jezičkih paketa (urađeno 17. dec 2026, sinonimi kasnije) |
| 246 | `ASSIGN` sa `ADD`, `PREPEND`, `REMOVE`, `DEFER`, `PATH`, `SAVE` i `LOAD`, na Neo sistemu montiranja (urađeno 17. dec 2026) |
| 247 | `ASK`, `IF WARN`, `ELSE`, `ENDIF`, `SKIP`, `LAB`, `FAILAT` u `EXECUTE` skriptama (urađeno 17. dec 2026) |
| 248 | `CHARSETCONVERT` (sa srpskim kodnim stranama) i `CHANGETASKPRI` (CHARSETCONVERT urađen 17. dec 2026; CHANGETASKPRI čeka prioritete zadataka u rasporedu) |
| 249 | `MOUNT SSH:`, `SMB:`, `P9:` i `MIRROR` sa planom |
| 250 | `AUTOMATE`, `NTP` i vremenska zona, `PING`, `ROUTE`, `TRACE` |
| 776 | D12 do D19: `HASH`, `TIMEIT`, `NEWER`, `PATHPART`, `TEE`, `REQUESTSTRING`, `REQUESTCHOICE`, `WAITFOR`, `BATTERY`, `NETSTAT`, `QUOTE` (16. decembar 2026, [MORPHOS.sr.md](MORPHOS.sr.md); u sledećim rundama kodiranja) |

Oko **5 čovek-meseci**: šabloni 0,5, `ASSIGN` 1, tok skripte 0,7, kodne strane i prioritet 0,5, montiranje i `MIRROR` 1,2, `AUTOMATE` i mrežne naredbe 1,1. Sami drajveri za montiranje ostaju računati u [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md) i [ADVANCED.sr.md](ADVANCED.sr.md).

## U planu: imenovani U/I handleri i SPEAK (dodato 29. novembra 2026)

U AmigaDOS-u ime sa dvotačkom nije uvek disk: `NIL:` guta sve, `CON:` je prozor, `PIPE:` spaja dva programa, a mrežni stekovi su dodali `TCP:`. Plan 9 je istu misao odveo dalje: mreža je folder (`/net/tcp`). Neo DOS dobija oboje, kroz Neo sistem montiranja ([PLAN9.sr.md](PLAN9.sr.md)), pa handler radi svuda gde radi ime fajla: `>`, `>>`, `<`, `COPY`, `TYPE`, skripte i Neo BASIC `OPEN`.

| # | U Neo DOS-u | Šta radi | Inspirisano (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| D12 | **`>NIL:`** | Baca izlaz: `COPY #? RAM: >NIL:` kopira tiho; `<NIL:` daje programu prazan ulaz. Poruke o greškama i dalje idu u prozor, osim ako napišeš `*>NIL:` | AmigaDOS `NIL:` (AmigaOS 1.0, 1985) | Unix `/dev/null` (1971), MS-DOS `NUL` |
| D13 | **`PIPE:`** | Imenovana cev između dva zadatka: `LIST >PIPE:fajlovi` u jednom prozoru, `SORT <PIPE:fajlovi` u drugom; `\|` u jednom redu ostaje kao današnji kratki oblik | AmigaDOS handler `PIPE:` (AmigaOS 1.3, 1988); Unix cevi (1973) | Unix imenovane cevi (`mkfifo`), Windows named pipes |
| D14 | **`TCP:host:port` i `UDP:host:port`** | Mrežna veza kao fajl: `ECHO "GET /" >TCP:pi.local:80`, `TYPE TCP:time.example:13`, `COPY izvestaj.txt TCP:nas.local:9000`; `TCP:LISTEN:9000` čeka jednu dolaznu vezu. **Brava** pita prvi put kad skripta otvori mrežu, beleži svaku vezu, a Dečja soba uopšte nema `TCP:` | Handler `TCP:` iz AmiTCP-a (Amiga, 1990-e; detalj treba proveriti); Plan 9 `/net/tcp` (Bell Labs, 1992) | `netcat` (1995), Bash `/dev/tcp` (1990-e) |
| D15 | **`SPEAK "tekst"` i `>SPEAK:`** | Čita tekst naglas: `SPEAK "Kopiranje je gotovo"`, `TYPE pesma.txt >SPEAK:`, `SPEAK FILE HOME:Pismo.txt VOICE srpski RATE 90`. Samo lokalni glasovi, ništa ne ide na internet: **Piper** za prirodne glasove (prvo srpski i engleski UK/US), **espeak-ng** kao mala zamena za svaki drugi jezik. Isti govorni servis daje **Pročitaj naglas** na desni klik na bilo koji tekst u Peru, Pismu, Listaj i Pregledaču, sa označenom reči koja se čita | AmigaOS `SAY` i handler `SPEAK:` sa `narrator.device` (Commodore, AmigaOS 1.0 do 1.3, 1985) | macOS `say` (2000-e), Windows Narrator (2000), Orca |

Pravila: handleri slušaju Bravu isto kao fajlovi; `TCP:` i `UDP:` su isključeni za skripte koje su stigle sa interneta dok ih ne dozvoliš; `SPEAK` ćuti kad je zvuk utišan i poštuje *Ne uznemiravaj*. `SPEAK` i *Pročitaj naglas* su deo i pristupačnosti ([UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md)).

### Koraci kodiranja za handlere i SPEAK

Posle koraka 273 ([ADVANCED.sr.md](ADVANCED.sr.md)):

| Korak | Posao |
| --- | --- |
| 274 | `NIL:` i `PIPE:` kao Neo handleri montiranja; `>`, `>>`, `<` i `*>` stižu do bilo kog handlera; i Neo BASIC `OPEN` |
| 275 | Handleri `TCP:` i `UDP:` (povezivanje i `LISTEN`), pitanje Brave i spisak veza, isključeno u Dečjoj sobi |
| 276 | Govorni servis (Piper, espeak-ng kao zamena), `SPEAK` i `SPEAK:`, *Pročitaj naglas* na desni klik u Peru, Pismu, Listaj i Pregledaču |

Oko **2,5 čovek-meseca**: `NIL:` i `PIPE:` 0,5, `TCP:` i `UDP:` sa Bravom 1, govorni servis i *Pročitaj naglas* 1. Glasovi za ostale jezike dolaze iz jezičkih paketa.

Vidi i [FEATURES.sr.md](FEATURES.sr.md) (odeljak 8j, Neo DOS), [AMIGA.sr.md](AMIGA.sr.md), [MORPHOS.sr.md](MORPHOS.sr.md), [EASTER-EGGS.sr.md](EASTER-EGGS.sr.md).
