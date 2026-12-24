# BOOPSI i LIBS: u Neo Boing Platinum OS-u: rasprava i predlog

11. decembar 2026. **Odluka vlasnika (11. decembar 2026): C sada, B posle Genode-a, D za 1.1.** Upisano u ROADMAP-1.0 kao koraci **1327** (C), **1328** (B) i **1329** (D) 24. decembra 2026; kod još nije menjan.
Pročitano: repo `RasVoja/Neo-OS-Beta-vibecoded` na `35b664e` (S-160), `system/libs/README`, `user/neo-gfx` (Neo Kit), `fortress/src/elf.rs`, `user/neo-rt`, [LOOK-AND-KIT.sr.md](LOOK-AND-KIT.sr.md), spisak kandidata za 1.1, stavka 4 (Application SDK).

## 1. Šta Neo danas ima

| Amiga ideja | Šta je na Amigi | Stanje u Neo-u (S-160) |
|---|---|---|
| `LIBS:` dodela | Folder sa `.library` fajlovima | **Postoji kao ime** (korak 655), pokazuje na `BOOT:libs/` gde je samo README |
| `OpenLibrary("ime", verzija)` | Učitavanje deljene biblioteke u toku rada, sa minimalnom verzijom | **Ne postoji.** Kernel učitava samo statičke ELF programe (`elf.rs` čita samo `PT_LOAD`), nema dinamičkog linkovanja |
| Jedna kopija koda za sve programe | Svi programi dele istu biblioteku | **Ne.** Svaki program nosi `neo-rt`, `neo-gfx` (Neo Kit) i `neo-keys` u sebi. Ispravka u kitu = ponovo izgraditi sve programe (to se ionako radi u ISO-u) |
| BOOPSI objekti i klase | `rootclass`, `gadgetclass`, `imageclass`, `icclass`; `NewObject`, `SetAttrs`, `GetAttr` | **Ne postoji.** Neo Kit je skup funkcija koje crtaju (`toolbar()`, `progress()`, `pie()`, `tabs()`) i `ListView` sa `Source` traitom |
| Atributi po tagovima | `OM_SET` / `OM_GET` sa listom (tag, vrednost) | Ne. Program sam drži stanje i poziva crtanje |
| Notifikacija između objekata | `ICA_TARGET`, `ICA_MAP`, `OM_NOTIFY` (klizač pomera polje bez koda) | Ne. Svaku vezu program piše ručno |
| Javne klase po imenu | `AddClass()`, treći autor doda klasu, svi je koriste | Ne |
| Datatypes kao BOOPSI klase | `picture.datatype`, `sound.datatype`, proširivo | Korak 226 samo **prepoznaje** vrstu fajla po bajtovima (`sniff`), nema klasa ni dekodera kao dodataka |
| MUI povrh BOOPSI | Grupe, automatski raspored, notify, podešavanja | Neo Kit je **inspirisan izgledom** MUI klasa (K1, K33-K40), ali **nema raspored (layout) ni notify** |

Ukratko: Neo je preuzeo **ime i raspored** (`LIBS:`) i **izgled MUI kontrola**, ali **ne** BOOPSI objektni model i **ne** Libraries mehanizam. `neo-ui.library`, `neo-rtg.library` i `neo-ahi.library` su za sada samo imena u README-u, vezana za Application SDK u 1.1.

## 2. Da li to ima smisla danas?

**Libraries model: da, ali u modernom obliku.**

| Šta je bilo dobro (uzeti) | Šta je danas loše (ne uzeti) |
|---|---|
| Verzija pri otvaranju (`OpenLibrary(ime, 39)`): program kaže šta mu treba | Sve u jednom adresnom prostoru, bez zaštite: greška u biblioteci ruši sve |
| Zamena implementacije bez diranja programa (Picasso96/CyberGraphX, AHI drajveri) | Tabela skokova (jump table) kao ABI: krhka, ručno održavana |
| Mali programi, jedna ispravka stiže svuda | Rust nema stabilan ABI, pa biblioteke moraju izvoziti `extern "C"` sloj |
| `LIBS:` kao jedno mesto, `ASSIGN LIBS: ADD` za dodatke | |

Važno za Tvrđavu i Genode (odluka 0001): na mikrokernelu biblioteka **ne može** da drži zajedničko stanje kao na Amigi. Deli se samo **kod** (Genode to već ima, `ld.lib.so`), a zajedničko stanje (ekran, zvuk, fontovi) mora biti **servis** iza poruka. Dakle: `neo-rtg.library` = tanak deljeni kod + RTG servis; `neo-ahi.library` = deljeni kod + zvučni servis. Isto kao AmigaOS 4 i MorphOS danas, samo sa zaštitom.

**BOOPSI: ideja da, binarni oblik ne.**

BOOPSI ideje su i danas osnova svakog toolkita: objekat sa atributima, veze bez koda, klase koje dodaju treći autori. Qt to zove *properties + signals/slots*, GTK *GObject + bindings*, SwiftUI i Flutter *reaktivno stanje*. Ono što ne treba prepisati doslovno: liste tagova kao `(u32, void*)` nisu bezbedne po tipu u Rust-u, a dispečer metoda preko jednog `DoMethod` broja je spor za otklanjanje grešaka. Neo verzija treba tipizirane atribute u Rust-u, sa tag-listom samo na granici za C i Neo BASIC.

## 3. Da li su LIBS: i BOOPSI klase dovoljni za SDK?

Ne. Same po sebi daju deljenje koda i objekte. Spoljnom koderu treba još ovo:

| # | Šta nedostaje | Zašto je bitno za SDK | Amiga/inspiracija |
|---|---|---|---|
| 1 | **Automatski raspored (layout grupe)** | Najveća rupa. Danas Neo programi crtaju na pikselima. Srpski tekst je duži od engleskog, ćirilica i latinica se menjaju uživo, korisnik menja font: bez rasporeda svaki prevod lomi prozore | MUI grupe (1993), ReAction `layout.gadget` (1999) |
| 2 | **Atributi + notifikacija** | "Klizač pomera broj" jednim redom umesto 30 linija; manje grešaka kod početnika | BOOPSI `ICA_TARGET` (1990), MUI `MUIM_Notify` |
| 3 | **Opis prozora van koda** (deklarativni fajl ili makroi) | Neo BASIC i budući vizuelni editor prave isti prozor; prevodioci vide tekstove | MUI makroi, Qt `.ui`, Slint jezik |
| 4 | **Stabilan ABI i verzije** | Program napravljen za 1.1 radi na 1.3 | `OpenLibrary` verzije, semver |
| 5 | **Pristupačnost** (stablo za čitač ekrana, tastatura svuda) | BOOPSI to nije imao; danas obavezno, i za decu i starije | AT-SPI, AccessKit (Rust) |
| 6 | **Lokalizacija u kitu** (katalozi) | Veza sa Language SDK-om | `locale.library` (1992) |
| 7 | **Bindinzi**: Rust prvi, C ABI za C/C++/Zig, Neo BASIC | Više jezika = više kodera | Amiga NDK |
| 8 | **Datatypes kao dodaci u sandboxu** | Novi format slike za sve programe odjednom, bez rizika | BOOPSI datatypes (AmigaOS 3.0, 1992) |
| 9 | **Rad u pozadini** | Prozor se nikad ne zamrzava | K38 je već u planu (korak 619) |
| 10 | **Dokumentacija, šabloni, simulator** | Već u Application SDK stavci | ROM Kernel Manuals, Be Book |

## 4. Opcije

Procene su grube, u čovek-mesecima (č-m) iste skale kao roadmap.

| Opcija | Šta | Cena | Prednosti | Mane |
|---|---|---|---|---|
| **A. Ostaviti kako jeste** | Statički Neo Kit, `LIBS:` prazan | 0 | Brzo, bezbedno, ISO se ionako gradi u celini | Nema klasa trećih autora, nema layout-a, SDK je samo "kopiraj naš kod" |
| **B. Prave `.library` (samo deljeni kod)** | Dinamički ELF, `OpenLibrary(ime, verzija)`, `extern "C"` sloj, `LIBS:` se puni | ~3-4 | Zamena implementacija (RTG/AHI), manji programi | Pisanje UI-a ostaje ručno; na Tvrđavi rad koji će se ponoviti na Genode-u |
| **C. "Neo BOOPSI" u Neo Kit-u** | Klase, tipizirani atributi, notifikacija, layout grupe, javne klase po imenu; za sada statički linkovano | ~4-6 | Najveća korist za SDK i Neo BASIC; K33-K40 (617-619) prirodno postaju klase | Postojeće programe treba postepeno prevesti na nove klase |
| **D. B + C + opis prozora** | `neo-ui.library` = Neo BOOPSI kao deljena biblioteka na Genode-u, `.neoui` opis prozora, servisi za RTG/zvuk | ~10-14 | Puna Amiga priča i SDK spreman za spoljne autore | Najskuplje; zavisi od prelaska na Genode |
| **E. Gotov Rust toolkit** (Slint, iced, egui) | Uzeti tuđi layout i model | ~3 integracija | Brzo do layout-a i pristupačnosti | Gubi se Neo/Amiga identitet i rad na Neo Kit-u; licence i `no_std` treba proveriti |

## 5. Predlog, odobren 11. decembra 2026

1. **Sada, pre Application SDK-a: opcija C.** Prvo layout grupe (tačka 1), pa atributi i notifikacija. Najbolje odmah uz korake 617-619, jer K33-K40 lako postaju prve klase (`List`, `Tabs`, `Lamp`, `Link`, `About`, `Process`, `ColorPicker`).
2. **Posle prelaska na Genode: opcija B**, jer Genode već ima deljene biblioteke; na Tvrđavi ne praviti dinamički loader koji će se baciti.
3. **Cilj za 1.1 Application SDK: opcija D**, sa pristupačnošću i lokalizacijom od prvog dana.
4. Amiga imena kao aliasi ostaju (`intuition`, `gadgetclass`, `OpenLibrary` u Neo BASIC-u), kako je već dogovoreno za LIBS.

**U roadmapu (koraci 1327 do 1329 od 24. decembra 2026):** "Neo BOOPSI: klase, atributi, notifikacija i layout u Neo Kit-u", grupa 1.0 uz 617-619, ~4-6 č-m; i za 1.1 "neo-ui.library kao deljena biblioteka + `.neoui` opis prozora", u Application SDK stavci.

**Srpski aspekt:** prvi primer u stazi "Moj prvi program" je red vožnje: klizač za sat povezan sa listom polazaka jednim redom notifikacije, prozor sam raste kad se prebaci na ćirilicu.

## 6. Šta je kodirano (runda 24, 24. decembar 2026)

| Deo | Gde | Običan korisnik | Napredni korisnik |
|---|---|---|---|
| Neo BOOPSI (1327, prvi deo) | `user/neo-ui` (neo-ui.library, i kao intuition.library) | nema šta da uči: programi je koriste | 12 javnih klasa sa Amiga imenima, 10 atributa sa tipom, beleške, raspored u grupama po težini, pogodak i klik, crtanje kroz `Paint`; 11 testova na hostu |
| Iz Neo DOS-a | `KLASE` (EN `CLASSES`), `UI NEW|TEXT|SET|GET|NOTIFY|CLICK|SHOW|LIST|CLEAR` | — | model objekata iz komandne linije i iz Neo BASIC-a kroz `DOS`; `UI SHOW` crta prozor slovima |
| Prave biblioteke (1328, prvi deo) | `OTVORIBIBLIOTEKU <ime> [<verzija>]` (EN `OPENLIBRARY`), `neo_ui::abi` | `LIBSTAT` pokazuje šta je otvoreno | prima Amiga imena (`intuition`, `graphics`), proverava najmanju verziju; `extern "C"` pozivi `neoui_new`, `neoui_set`, `neoui_get`, `neoui_notify`, `neoui_set_text`, `neoui_version` ostaju isti kad deljeni `.library` stigne sa Genode-om |

Još nije urađeno: radni sto koji crta Neo BOOPSI prozore (Neo Kit prozor sa 617 do 619), fokus tastature i Tab između objekata, `NEWOBJECT` kao reči Neo BASIC-a (danas kroz `DOS "UI NEW ..."`), sami deljeni `.library` fajlovi (posle Genode-a).

**Moj prvi program, red vožnje (primer za SDK, nije u OS-u):** isti niz naredbi kao u engleskom dokumentu (`UI NEW group` ... `UI SHOW`). Klizač za sat jednom beleškom upisuje vrednost u tekst, dugme *Sada* vraća sat na 12, a sa dužim ćiriličnim natpisom prozor sam raste.

### Runda 25: Neo BASIC i tastatura

| Deo | Običan korisnik | Napredni korisnik |
|---|---|---|
| Reči Neo BASIC-a `NEWOBJECT(klasa$[, roditelj])`, `SETATTR id, atribut$, vrednost`, `GETATTR(id, atribut$)`, `NOTIFY izvor, atribut$, [kada,] cilj, atribut$[, vrednost]` | — | program pravi iste objekte kao `UI` (i `DOS "UI SHOW"` ih crta); tekst ide sa `SETATTR id, "text", t$` |
| Tastatura: Tab, Shift+Tab, strelice, razmak | Tab ide između dugmadi i klizača, razmak pritiska | `UI TASTER TAB|NAZAD|LEVO|DESNO|GORE|DOLE|RAZMAK` (EN `UI KEY ...`); klizač ide za jedan, gore i dole za desetinu; objekat sa fokusom se crta `<--->` |
| Jedan poziv za skripte | — | `Ui::call(op, brojevi, reči)`, brojevi `CALL_NEW` do `CALL_TEXT`, koje Neo BASIC-ov `Host::ui` prosleđuje |

Red vožnje u Neo BASIC-u je isti program kao u engleskom dokumentu (`g = NEWOBJECT("group")` ... `DOS "UI SHOW"`).

### Runda 26: još iz MUI 4 i MUI 5 (617 do 619, K33 do K39)

| K | Šta | Običan korisnik | Napredni korisnik |
|---|---|---|---|
| K33, K40 | Redovi spiska: uredi na mestu, dodaj, ukloni, pomeri, složi | spisak se slaže srpskim redom (č posle c, đ posle d; ćirilica po azbuci) i pokazuje strelicu | `Ui::set_row`, `add_row`, `remove_row`, `move_row`, `sort_rows`; `UI RED|DODAJ|UKLONI|POMERI|SLOŽI` (EN `UI ROW|ADD|REMOVE|MOVE|SORT`) |
| K34 | Kartice: dodaj, zatvori, pomeri | izabrana kartica ide sa svojim jezičkom | isti pozivi za redove, nad karticama |
| K35 | Lampica | oblik za svako stanje, nikad samo boja: `( )` isključeno, `(*)` uključeno, `(~)` čeka, `(!)` greška | `state` od 0 do 3 |
| K36 | Veza | pokaže adresu pre nego što se otvori u Putniku | tekst `natpis|adresa`, `Ui::link_address`, razmak ili klik je pritiska |
| K38 | Rad u pozadini | traka pokazuje dokle je stigao, `40 %` | klasa `process`, `value` od `min` do `max` |
| K39 | Birač boja | boja i njen hex kod; strelice menjaju nijansu, gore i dole svetlinu | `colour`, `to_hsv`, `from_hsv`, `hex`; `UI BOJA <id> #rrggbb|KILIM <n>`, `UI KILIM` (paleta Pirotskog ćilima) |
| 1328 | `VERSION <biblioteka>` | `VERSION intuition.library` kao na Amigi | verzija, Amiga ime i programi koji je nose |

Još nije urađeno: prevlačenje za novi redosled na stolu (traži Neo BOOPSI prozore na stolu), zapamćene širine kolona, K37 jedan prozor O programu, K40 setovi dugmadi iz fajla teme, pipeta i skorašnje boje.

### Runda 27: jedan prozor O programu (K37)

`OPROGRAMU <program>` (EN `ABOUT`) pravi isti prozor O programu za svaki program od objekata neo-ui.library: ime i verzija (njen `$VER:`), na čemu je, licenca, gde su autori i prevodioci, veza do uputstva i dugme U redu. Prozor raste sa dužim srpskim ili ćiriličnim redom. Napredni korisnik: stranica programa u `progdocs.rs` je jedino mesto koje se popunjava.

## Inspired by

| Izvor | Platforma | Godina |
|---|---|---|
| Exec Libraries, `OpenLibrary`, `LIBS:` | AmigaOS 1.0 (Commodore) | 1985 |
| BOOPSI (Object Oriented Intuition) | AmigaOS 2.0 (Commodore) | 1990 |
| BOOPSI datatypes | AmigaOS 3.0 (Commodore) | 1992 |
| MUI (Stefan Stuntz) | Amiga | 1993 |
| ClassAct / ReAction | Amiga, AmigaOS 3.5 | 1997 / 1999 |
| Zune (otvoreni MUI) | AROS | 2000-te |
| Qt properties, signals i slots | Trolltech | 1995 |
| GObject | GTK 2 | 2002 |
| Deljene biblioteke i sesije | Genode | 2008 i dalje |
