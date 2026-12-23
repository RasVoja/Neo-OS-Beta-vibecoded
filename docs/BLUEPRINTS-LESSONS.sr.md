# Šta DreamCatcher i Neo BASIC mogu da nauče od Blueprints-a

[English](BLUEPRINTS-LESSONS.md) · **Srpski** · Usvojeno 23. decembra 2026 (vlasnik: *„Ugradi”*) · samo dokumentacija, ništa nije kodirano · **[lite]**

Vlasnik je pitao (23. decembar 2026): *„Šta možemo da naučimo za DreamCatcher i Neo BASIC od Blueprints-a (Blueprints Visual Scripting) firme Epic Games?”* Ova strana čita Epic-ovu javnu dokumentaciju za Blueprints, poredi je sa onim što Neo već planira i predlaže šta da uzmemo. **Uzimamo samo ideje.** Unreal Engine i njegov editor su pod Epic-ovom licencom, pa u Neo ne ide ni kod, ni slike, ni imena Epic-ovih proizvoda; Neo ostaje GPLv3.

## 1. Šta je Blueprints, ukratko

| Deo Blueprints-a | Šta radi | Izvor |
| --- | --- | --- |
| **Čvorovi i žice** | Program je graf. Beli **izvršni priključci** (trougao) kažu *šta se sledeće izvršava*; **priključci za podatke** prenose vrednosti. Čvor se izvršava tek kad do njegovog izvršnog priključka stigne tok | Epic, *Overview of Blueprints Visual Scripting* |
| **Priključci sa tipom** | Svaki tip vrednosti ima svoju boju priključka (broj, tekst, da/ne, objekat, vektor); žica spaja samo priključke koji se slažu, ili editor ponudi čvor za pretvaranje | Epic dokumentacija; boje poznate iz editora, spisak *treba proveriti* |
| **Čisti čvorovi i čvorovi akcije** | *Čisti* čvorovi (bez izvršnih priključaka) samo računaju vrednost; čvorovi akcije nešto menjaju i stoje na izvršnoj žici | Epic, *Exposing C++ to Blueprints* (`BlueprintPure`) |
| **Događaji** | Čvor događaja nema ulazni izvršni priključak i pokreće se kad se nešto desi (dodir, taster, tajmer) | Epic, *Overview* |
| **Funkcije i makroi** | Funkcija ima jedan ulaz i jedan izlaz i može se pozvati sa drugog mesta; makro se kopira u graf pri prevođenju i može imati više izvršnih izlaza (dobro za kontrolu toka) | Epic, *Overview* |
| **Vrste Blueprint-a** | Class, Level (jedan po nivou, preuzeo ulogu Kismet-a), Interface (samo imena, bez koda), Function Library, Macro Library, samo podaci (samo promenjene vrednosti), Editor Utility | Epic, *Overview*; Epic blog *What can you do with Blueprints*, 4. april 2014 |
| **Construction Script** | Pokreće se kad se objekat postavi i ponovo u editoru kad god mu se promeni svojstvo, pa rezultat vidiš odmah | Epic, *Overview* |
| **Debager** | Tačke prekida na čvorovima, praćenje priključaka, pređeš mišem preko priključka i vidiš vrednost dok je program pauziran, trag izvršavanja, stek poziva koji meša Blueprint i nativne C++ funkcije, biraš koji primerak pratiš | Epic, *Blueprint Debugger* |
| **Podela Blueprint i C++** | Dva razloga za C++: **brzina** i **složenost izraza** (veliki podaci, tekst, teška matematika lakše se čitaju kao kod). C++ se pokazuje Blueprints-u oznakama: `BlueprintCallable`, `BlueprintPure`, `Latent` (čeka, npr. pauza), `ExpandEnumAsExecs` (izbor postaje izvršni izlazi), `DeprecatedFunction` sa porukom, `AdvancedDisplay`, i *Implementable Events* koje dizajner popuni | Epic, *Exposing C++ to Blueprints Visual Scripting* |
| **Istorija** | Kismet u Unreal Engine 3 (oko 2006, *treba proveriti*), Blueprints u Unreal Engine 4 (2014); **Blueprint Nativization** (pretvaranje grafa u C++) je **uklonjen u Unreal Engine 5.0**; Verse (2023) radi na Blueprint virtuelnoj mašini (izjava iz zajednice, *treba proveriti*) | Epic blog 2014; Unreal forum, tema *Why was Blueprint Nativization removed?* (2021) |

## 2. Šta Neo već ima

Neo BASIC već planira „jedan program, više lica” ([NEO-BASIC.sr.md](NEO-BASIC.sr.md), odeljak 10): blokovi (V1), prikaz toka (V2), scena (V3), lista događaja (V4), putanje (V5) i žive vrednosti (V6), koraci 515 i 516 u 1.0; DreamCatcher mapa postaje program i nazad (M1 do M6, korak 517). Predlog za izvoz ([BASIC-EXPORT-PROPOSAL.sr.md](BASIC-EXPORT-PROPOSAL.sr.md), PR #282, koraci 976 do 990) dodaje panel svojstava i menjanje koda dok je program pauziran (979), biranje komande i dopunu reči (980), port za skripte i snimač makroa koji piše Neo BASIC (983), `neo-blocks.library` (984) i *Pusti ovu mapu* (985). Blok Mozga (816 do 831) donosi „Pokaži mi kako” (818) i Radne listove (819).

Dakle Neo-u ne treba drugi vizuelni jezik. Blueprints uči **kako lice sa grafom postaje ozbiljan alat**: tipovi na žicama, pravi debager, čiste granice između brzog nativnog dela i lakog dela, i uredni veliki grafovi.

## 3. Šta da naučimo: tabela

Verzije: **1.0** samo gde korak čini prikaz toka iz 1.0 (515) upotrebljivim; ostalo u 1.1 do 1.3. Svaka ideja dobija GUI stavku, Neo DOS komandu i Neo BASIC reč (pravilo vlasnika od 18. decembra 2026) i stavku u meniju.

| # | Ideja | Šta Neo dobija | Gde (meni, Neo DOS, Neo BASIC) | Inspired by (izvor, platforma, godina) | Verzija | Srpski ili jugo ugao | Korak (predlog) | Procena |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| BP1 | **Priključci i žice sa tipom** | U prikazu toka (V2) svaki priključak ima tip: broj, tekst, da/ne, slika, zvuk, fajl, lista, Neo objekat; **boja i oblik** (krug, kvadrat, romb, da čitaju i daltonisti i deca); pogrešna žica se ne zakači, a editor ponudi čvor za pretvaranje (broj › tekst); *čisti* čvorovi bez izvršnih priključaka za vrednosti, **čvor formule** (ukucaš `a*b+c`, dobiješ mali graf, i nazad) | Neo BASIC › Prikaz › Tok; `FLOW TYPES ON`; tekstualni prikaz pokazuje iste tipove kao sufikse `%`, `$` i `?` | Blueprints priključci sa tipom i `BlueprintPure` (Epic, Unreal Engine 4, 2014); LabVIEW obojene žice (National Instruments, 1986); čvor Math Expression (Epic, *treba proveriti*) | 1.0 | Srpski izrazi: *čvor* (node), *priključak* (pin), *žica* (wire), *izvršna žica* (exec wire); slika žica koju razume svako ko je lemio **Galaksiju** (Voja Antonić, 1983; uputstvo za gradnju u specijalnom izdanju *Računari u vašoj kući*) | 1131 | 1,5 č-m |
| BP2 | **Živi debager na grafu** | F9 na čvoru postavlja tačku prekida (isto u blokovima, toku, sceni i tekstu); dok je pauzirano, pređeš mišem preko priključka i vidiš vrednost; lista **Prati**; izvršne žice **svetle** duž puta koji se izvršio (mirno, bez svetla uz *Manje pokreta*); trag izvršavanja; jedan stek poziva sa Neo BASIC procedurama i nativnim pozivima biblioteka ispod njih; biraš koji pokrenuti primerak programa pratiš | Neo BASIC › Debag › Tačka prekida, Prati, Trag; `BREAK AT 120`, `WATCH score`, `TRON` i `TROFF` (klasične BASIC reči za trag; Neo DOS `TRACE` ostaje mrežna komanda); Neo DOS `BASIC DEBUG prog` | Blueprint Debugger (Epic, Unreal Engine 4 i 5); Scratch blokovi koji svetle (MIT, 2007); Amiga MonAm i SAS/C CodeProbe debager (1980-te, *treba proveriti*) | 1.0 | Dijana kaže vrednost običnim srpskim ili engleskim pored priključka (*„rezultat je 7”*); trag može da se odštampa kao listing iz časopisa iz 1980-ih | 1132 | 2 č-m |
| BP3 | **Pretraga čvorova po kontekstu** | Desni klik na tablu, ili izvučeš žicu iz priključka u prazno: lista pokazuje **samo čvorove koji odgovaraju tipu tog priključka**, na srpskom (latinica i ćirilica) i engleskom, sa sinonimima | Prikaz toka › desni klik › Dodaj čvor; ista lista kao 980 *Izaberi komandu* | Blueprint meni akcija po kontekstu (Epic, 2014); IntelliSense (Microsoft, 1997) | 1.0 | Pretraga nalazi čvor po srpskoj ili engleskoj reči (`PONAVLJAJ` i `REPeat` su jedan čvor), na dvojezičnim rečima iz koraka 815 | 1137 | 0,5 č-m |
| BP4 | **Skupi u proceduru, funkciju ili makro** | Izabereš grupu čvorova › *Skupi u proceduru*: postaje `DEFine PROCedure` (jedan ulaz, jedan izlaz) ili **makro** (kopira se na mesto, može imati više izvršnih izlaza, za sopstvene čvorove nalik na `IF`); lokalne promenljive; biblioteke procedura i makroa deljene među programima kao `MODULE` | Prikaz toka › Uredi › Skupi u…; `MODULE`, `USE` (512) | Blueprint funkcije, makroi, Collapse Nodes, Function i Macro Library (Epic, 2014); AmigaBASIC `SUB` (Microsoft za Commodore, 1985) | 1.1 | Zajednička srpska školska biblioteka procedura (`CRTAJ_ZASTAVU`, `PITAJ_ODGOVOR`) u Neo Školi | 1133 | 1 č-m |
| BP5 | **Čvorovi događaja i objave** | Čvorovi događaja (crveno zaglavlje, bez ulaznog izvršnog priključka): `ON CLICK`, `ON KEY`, `EVERY` (511); program može da **objavi svoj događaj** („nivo gotov”), a drugi programi ili Pločice se **prijave** na njega, kroz Lux port | Prikaz toka › Dodaj › Događaj, Objavi; `ANNOUNCE "done"`, `ON ANNOUNCE`; Neo DOS `PORT LISTEN` | Blueprint događaji i Event Dispatchers (Epic, 2014); ARexx portovi (Amiga, 1987); SymbOS poruke između zadataka (Prodatron, 2006) | 1.1 | Pločica na Traci koja sluša događaj školskog zvona iz *Školskog zvona* (960) | 1134 | 1 č-m |
| BP6 | **Interfejsi: „ovaj objekat ume da…”** | Imenovano obećanje bez koda (*ume da štampa*, *ume da pušta*, *ume da se pokaže u Sobi*); svaki Neo objekat, datatype ili Neo BASIC program koji drži obećanje pojavljuje se u čvorovima i menijima kojima treba; DreamCatcher veze ih znaju | Neo BASIC › Ubaci › Interfejs; `CAN "print"`; Podešavanja › Biblioteke pokazuju ko drži koje obećanje | Blueprint Interfaces (Epic, 2014); Amiga datatypes (Commodore, 1992); BOOPSI metode (Commodore, 1990) | 1.1 | Imena interfejsa na oba jezika u katalozima (*ume da štampa*) | 1135 | 1 č-m |
| BP7 | **Skripta za postavljanje na sceni** | Svaki objekat na sceni (V3) ili na DreamCatcher tabli može imati deo **Postavljanje** koji radi dok uređuješ, kad god se promeni svojstvo, pa rezultat vidiš odmah (ograda sa *broj = 8* nacrta osam stubova); nikad ne dira fajlove van svog projekta | Prikaz scene › objekat › Postavljanje; `ON SETUP` | Blueprint Construction Script (Epic, 2014); HyperCard `openCard` (Apple, 1987) | 1.1 | Primer u Neo Školi: *kolo* od N igrača u krugu, crta se dok menjaš N | 1136 | 1 č-m |
| BP8 | **Nativno i lako, čisto podeljeno (pouka Blueprint i C++)** | Rust biblioteke u `LIBS:` opisuju šta pokazuju Neo BASIC-u u malom opisnom fajlu (kao Amiga `.fd` fajlovi): *može da se pozove*, *čista*, *čeka* (latent), *izbor kao izlazi*, *penzionisana, koristi X* sa porukom, *napredno* (skriveno dok ne zatražiš), i **događaji koje popunjava Neo BASIC procedura**. Iz tog jednog fajla automatski nastaju Neo BASIC reč, Neo DOS komanda, čvor toka i red pomoći (pravilo DOS/GUI/BASIC). Profajler označi sporo mesto i predloži *prebaci ovo u biblioteku*. **Bez nativizacije**: Epic ju je uklonio u 5.0, pa Neo drži jedan put kroz bajt-kod i ubrzava biblioteke | Podešavanja › Biblioteke › *Šta nudi*; `LIBSTAT` (861) pokazuje izvezene reči; Neo BASIC › Debag › Profil; Brain SDK (831), `neo-basic.library` (865) | `UFUNCTION` oznake i *Balancing Blueprint and C++* (Epic, 2014 do 2018); Blueprint Nativization uklonjen (Unreal Engine 5.0, 2022); Amiga `.fd` fajlovi i `fd2pragma` (Commodore, od 1985) | 1.1 | Srpski redovi pomoći nastaju iz istog opisnog fajla, pa biblioteka nikad nije napola prevedena | 1138 | 2 č-m |
| BP9 | **Snimač koji piše graf** | Blueprints **nema** snimač makroa (njegovi *makroi* su grafovi za ponovnu upotrebu). Neo spaja oba: *Gledaj me* (983) snima klikove u bilo kom programu i piše Neo BASIC, a isti snimak se otvara kao **graf toka koji se uređuje**, sa priključcima sa tipom, koji može da se skupi u makro (BP4) i dobije taster ili Pločicu | Alati › Gledaj me › *Otvori kao graf*; `RECORD MACRO`, `FLOW "macro"` | Excel VBA snimač (Microsoft, 1993); Blueprint makroi (Epic, 2014); Apple Shortcuts (2018) | 1.1 | Gotov snimljen primer: popunjavanje srpskog obrasca *zahtev* u Peru | 1139 | 0,5 č-m |
| BP10 | **Uredni veliki grafovi, a ispod tekst** | Okviri za komentare u boji, tačke za preusmeravanje žica, poravnaj i ispravi, obeleživači, mini-mapa; **graf se čuva kao Neo BASIC tekst** sa malim oznakama rasporeda, nikad kao binarni fajl, pa Vremeplov i git pokazuju čitljivu **razliku**, a dve verzije mogu da se spoje; *Kopiraj* stavlja tekst u klipbord koji se lepi u poruku ili mejl | Prikaz toka › Rasporedi; Vremeplov › Uporedi; `FLOW DIFF a b` | Blueprint okviri za komentare, reroute čvorovi i Diff alat (Epic); pouka iz spajanja binarnih Blueprint `.uasset` fajlova (korisnici Unreal-a, *treba proveriti*); Godot VisualScript uklonjen u Godot 4 (2023) jer je tekst ostao glavno lice (*treba proveriti*) | 1.1 | Okviri za komentare primaju ćirilicu i latinicu odjednom; štampani listing sa QR kodom (988) nosi i graf | 1140 | 1 č-m |
| BP11 | **Lice sa grafom za automatizaciju u svakom programu** | `neo-blocks.library` (984) dobija i lice toka: Magellan pravila, Startup Editor, Neo DOS skripte i skripte čvorova u DreamCatcher-u (985) mogu da se vide i uređuju kao grafovi čvorova sa tipom, sa istim debagerom | Bilo koji program › Alati › Automatizacija › *Pokaži kao tok*; `FLOW "S:startup-sequence"` | Blueprint Level i Editor Utility Blueprints (Epic, 2014); Node-RED (IBM, 2013, Apache-2.0); Quartz Composer (Apple, 2005) | 1.2 | Gotovi tokovi za srpsku upotrebu: pretvaranje fascikle ćirilica ↔ latinica, PDF obrasci sa *eUprave* razvrstani u fasciklu (ideja, *treba proveriti*) | 1141 | 1,5 č-m |
| BP12 | **Akteri sa komponentama za igre iz 1.3** | U alatima za igre iz 1.3 (924 do 940) sprajt ili objekat u Sobi je **akter** sastavljen od komponenti (slika, zvuk, sudar, kretanje, putanja V5) sa svojim grafom događaja; potomci samo sa podacima menjaju samo vrednosti (*Šumski Bane* sa većom brzinom) | Alati za igre › Akter; `ACTOR`, `COMPONENT` | Blueprint Class, komponente i Blueprints samo sa podacima (Epic, 2014); Kismet (Unreal Engine 3, oko 2006, *treba proveriti*); Klik & Play (1994) | 1.3 | Primeri aktera iz igara za 1.3: *Trolejbus 28*, *Dijanin trag*, *Uskoci* | 1142 | 2 č-m |

**Zbir: 15 č-m.** 1.0: 4 č-m (1131, 1132, 1137); 1.1: 7,5 č-m (1133 do 1136, 1138 do 1140); 1.2: 1,5 č-m (1141); 1.3: 2 č-m (1142). Brojevi 1131 do 1142 su predlog jer brojeve 1102 do 1130 drže drugi otvoreni predlozi (Enforcer 1102 do 1113, PR #290; uvoz u pregledač 1114 do 1117, PR #294; Jednostavan izgled 1118, PR #289; igre koje koriste ceo sistem 1114 do 1130, PR #293); ako se oni pomere, pomeraju se i ovi.

## 4. Šta ne uzimamo

| Ne uzimamo | Zašto |
| --- | --- |
| Jezik samo od grafa | Godot je uklonio poseban VisualScript u Godot 4, a korisnici Blueprints-a teški deo drže u C++; u Neo-u graf ostaje lice istog Neo BASIC teksta (pravilo odeljka 10) |
| Binarne fajlove grafa | Ne mogu da se porede ni spajaju; Neo čuva tekst |
| „Špagete” kao podrazumevano | Veliki grafovi traže skupljanje (BP4), okvire za komentare i čvor formule (BP1); Mozak može jednom da predloži *skupi ovo*, nikad sam |
| Nativizaciju (graf u C++ pa u mašinski kod) | Epic ju je uklonio u Unreal Engine 5.0; jedan put kroz bajt-kod plus brze biblioteke (BP8) lakše ostaje ispravan |
| Epic-ov kod, crteže, imena ili Unreal izgled | Licenca Unreal Engine-a; Neo uzima samo ideje i navodi izvor |
| AI iz oblaka da piše grafove | Nije u Neo-u (pravilo od 11. decembra 2026); samo offline Neo asistent (668 do 672) u 1.2 |

## 5. Otvorene biblioteke za proveru pre kodiranja

| Biblioteka | Za šta | Licenca |
| --- | --- | --- |
| `egui_node_graph` / `egui-snarl` (Rust) | Crtanje table sa čvorovima u Rust GUI-ju | MIT ili Apache-2.0, *treba proveriti* |
| imnodes (C++) | Uzor za priključke i pogađanje žice mišem | MIT, *treba proveriti* |
| Rete.js | Veb izvoz grafa (veb izdanje iz 977) | MIT, *treba proveriti* |
| Node-RED | Ideje za debagovanje tokova i pakete čvorova | Apache-2.0 |

## 6. Izvori

- Epic Games, *Overview of Blueprints Visual Scripting in Unreal Engine*, dev.epicgames.com (pročitano 23. decembra 2026)
- Epic Games, *Blueprint Debugger in Unreal Engine*, dev.epicgames.com
- Epic Games, *Exposing C++ to Blueprints Visual Scripting*, dev.epicgames.com
- Epic Games, *Coding in Unreal Engine: Blueprint vs. C++*, dev.epicgames.com
- Epic Games blog, *What can you do with Blueprints?*, 4. april 2014
- Epic Games tech blog, *Balancing Blueprint and C++*, 17. avgust 2018 (strana nije mogla da se učita iz oblaka, naslov i datum iz pretrage)
- Unreal Engine forum, *Why was Blueprint Nativization removed?* (2021) i *Who invented Blueprints?*

## 7. Odluke za vlasnika

| # | Pitanje | Predlog |
| --- | --- | --- |
| D1 | Uzeti BP1 do BP12 kao korake 1131 do 1142? | Da, kao u tabeli |
| D2 | BP1, BP2 i BP3 u 1.0 (uz prikaz toka iz koraka 515)? | Da; bez tipova i debagera prikaz toka u 1.0 ostaje igračka |
| D3 | Neo reči: *čvor, priključak, žica* na srpskom, *node, pin, wire* na engleskom? | Da |

Vidi i [NEO-BASIC.sr.md](NEO-BASIC.sr.md), [DREAMCATCHER.sr.md](DREAMCATCHER.sr.md), [BRAIN.sr.md](BRAIN.sr.md), [BASIC-EXPORT-PROPOSAL.sr.md](BASIC-EXPORT-PROPOSAL.sr.md) (PR #282), [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md).
