# Šta Neo još uzima od NixOS-a: paketi po grupama, Riznica kao polica, generacije (koraci 878 do 884)

Vlasnik je pitao (17. decembar 2026): *„Šta takođe može da se preuzme od NixOS-a? Recimo jasan, pregledan instaler po vrstama paketa i u suštini po većim paketima (programi, igre, učionica...), selektivni instal sa mogućnošću kasnijeg jednostavnog dodavanja (npr. kao na Steamu, praktično doinstalacije na klik).“* Istog dana je na kartici usvojio svih sedam predloga (*„Da, sve (N1-N7)“*). Samo dokumentacija, ništa nije kodirano. Engleski: [NIXOS.md](NIXOS.md).

## Šta je NixOS

NixOS je Linux distribucija zasnovana na menadžeru paketa Nix: ceo sistem (paketi, servisi, korisnici, podešavanja) zapisan je u konfiguracionim fajlovima; svaki paket živi odvojeno u `/nix/store` pod imenom napravljenim od njegovih tačnih zavisnosti, pa ažuriranje nikad ne prepisuje staru verziju; svaka ponovna izgradnja je nova **generacija** koju možeš da izabereš u meniju pri startu; a isti fajl pravi isti sistem na drugom PC-ju.

## Šta Neo već ima (ne ponavljamo)

| Šta | Gde |
| --- | --- |
| **Neo recept**: ceo tvoj Neo u jednom čitljivom tekstualnom fajlu, `RECIPE SAVE` / `RECIPE APPLY`, NixOS je već naveden kao uzor | korak 358, [MODERN-OS.sr.md](MODERN-OS.sr.md) (29. novembar 2026) |
| Deset verzija svakog snimljenog podešavanja (ideja generacija za podešavanja) | 277, 278 (kodirano) |
| Obnova: potpisan A/B sistem, *Vrati se* jednim klikom | 279, 280 |
| Meni pri startu: prethodni sistem, *kad je poslednji put radilo*; lestvica Prve pomoći | 234, 504 do 507 |
| **Neo Starter Pack**: paketi iz Riznice pri prvom pokretanju (Škola, Kancelarija, Stvaralaštvo, Retro, Razvoj) | 244 ([ADVANCED.sr.md](ADVANCED.sr.md), X11) |
| *Daj samo ovo*, izdavači i verzije u Riznici | 780, 785 |
| Arkada čuva prethodni emulator za povratak jednim klikom | [GAMES.sr.md](GAMES.sr.md) |

## Novi koraci

| Korak | Šta | Verzija | Oko |
| --- | --- | --- | --- |
| 878 | **Ekran instalera *Šta da instaliram***: grupe Osnovno, Kancelarija, Učionica, Stvaralaštvo, Igre, Retro i Arkada, Muzika, Razvoj, svaka sa veličinom i kratkom rečenicom; tri izbora *Lite*, *Sve*, *Po mom izboru*. Iste grupe kao Starter Pack (244), pa prvo pokretanje pita samo ono što instaler nije. Neo DOS `INSTALL GROUPS`, `INSTALL DO … GROUPS=office,classroom` | 1.0 | 1 č-m |
| 879 | **Riznica kao polica**: grupe su police sa omotima, svaki program i paket pokazuje *Instalirano* ili *Dodaj*; *Dodaj* i *Ukloni* jednim klikom, preuzimanje u pozadini sa progress barom trenutnog izgleda; *Ukloni* ne ostavlja ništa (program je jedan folder-paket); **paketi bez interneta** sa USB stika ili ISO-a (`TREASURY ADD FROM USB0:`) | 1.0 | 2 č-m |
| 880 | **Generacije programa**: svaka promena u Riznici zapiše novu numerisanu generaciju (spisak programa i verzija, u skladištu gde se isti fajlovi čuvaju jednom); *Restart › Pokreni prethodnu generaciju* i ista stavka u meniju pri startu; *Ukloni stare generacije* oslobađa prostor. Sistem `SYS:` ostaje A/B kao i do sada. Neo DOS `GEN LIST`, `GEN BACK`, `GEN CLEAN` | 1.1 | 3 č-m |
| 881 | **Recept kao živ fajl u `ENV:`** (`ENV:Neo.recipe`): izmeniš tekst, Neo pokaže plan rečenicama (šta se dodaje, uklanja, menja), *Primeni* pravi novu generaciju. **Recept za učionicu**: nastavnik pripremi jedan recept na USB stiku i podesi 30 računara isto, bez mreže | 1.1 | 1,5 č-m |
| 882 | **Dve verzije istog programa jedna uz drugu** (stari i novi GIMP), svaka sa svojom stavkom u meniju dok se obe čuvaju; *Vrati prethodnu verziju* po programu u Riznici | 1.1 | 1 č-m |
| 883 | **Probaj**: pokreni program iz Riznice bez instaliranja; ne dobija stavku u meniju i nestaje posle restarta (živi u `TEMP:`). Neo DOS `PROBAJ gimp` (EN `TRY`) | 1.1 | 1 č-m |
| 884 | **Stanje sistema** u Mapi sistema (779): trenutna generacija, šta se razlikuje od Recepta (program dodat ručno, promenjeno podešavanje) sa *Upiši u Recept* ili *Vrati* | 1.1 | 0,5 č-m |
| | **Koraci 878 do 884** | | **10 č-m**: 1.0 = 3, 1.1 = 7 |

Svi koraci idu u programe koje Neo već ima (Instaler, Riznica, Restart, meni pri startu, Neo DOS, Mapa sistema). Svaki dobija mesto u start meniju i stavku u pull-down meniju: Riznica › *Police*, Neo meni › *Restart* › *Prethodna generacija*, Riznica › *Probaj*.

## Neo Zen: šta ne uzimamo

| NixOS | Neo |
| --- | --- |
| Nix jezik | Recept su obične rečenice na srpskom ili engleskom; dete klikne *Dodaj*, profesionalac otvori tekst |
| Putanje sa heševima (`/nix/store/…`) | ostaju skrivene; korisnik vidi imena i verzije |
| Flakes, kanali, overlays | jedna Riznica, potpisana, sa planom rečenicama |
| Kompajliranje iz izvornog koda na tvom PC-ju | Neo serveri grade i potpisuju, PC samo preuzima |
| Nalog ili oblak | nikad; sve radi bez interneta, bez AI-ja |

## Srpski ugao

Grupa **Učionica** prati nastavni plan informatike u osnovnoj školi (5. do 8. razred); recept za učionicu na USB stiku odgovara školama sa sporim internetom; imena grupa i paketa na ćirilici i latinici; Retro polica ima Galaksiju.

*Inspirisano: Nix (Eelco Dolstra, 2003), NixOS (Eelco Dolstra, 2003/2006), Steam biblioteka (Valve, 2003), Fedora Silverblue (Fedora, 2018), MorphOS paket Chrysalis, `nix-shell` i `nix run` (Nix, 2000-te; za Probaj).*
