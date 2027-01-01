# Pero: priručnik

[English](QUILL.md) · U čemu je Quill dobar, uz DreamCatcher i LibreOffice: [QUILL-GUIDE.sr.md](../QUILL-GUIDE.sr.md)

Pero je program za pisanje, mali Word: običan tekst (`.txt`), Markdown (`.md`), HTML (`.html`), LibreOffice (`.odt`) i Word (`.docx`). Vrsta dolazi od imena fajla. Lako na vrhu: papir na kome pišeš. Moć ispod: isti fajl iz Neo DOS-a, njegovi stilovi, njegovi izvozi.

![Pero na stranici](../img/quill/quill-strana-sr.png)

U Neo DOS-u isto poglavlje daje `PRIRUCNIK PERO`; lekcija je `UCI PERO`; kratka pomoć je F1 u prozoru ili `HELP PERO`.

## Vodič za korisnika

| Zadatak | Kako |
| --- | --- |
| Nov dokument | Neo meni › Programi › Pero, ili `PERO OTVORI DH0:Documents/pismo.md`; dugme **+** na traci daje šablone: pismo, dopis, biografija, seminarski rad, faktura, pozivnica, recept. Poslednji red čuva ovaj dokument kao tvoj šablon (`DH0:Templates/`) |
| Pisanje | Kucaj na stranici kao na papiru; Enter je nov pasus (ili sledeća stavka). Srpska slova rade uz srpski raspored tastature. F5 menja tri prikaza: *Stranica* (papir, pravi fontovi, zaglavlje), *Nacrt* (brzo pisanje, sve isti font) i *Oznake* (šta je u fajlu) |
| Slova | Obeleži reči pa izaberi font, veličinu, **B**, *I*, U, boju ili marker na traci; bez obeleženog važi za ono što sledeće kucaš. Fontovi uz sistem imaju srpsku latinicu i ćirilicu (Caladea samo latinicu); svoje `.ttf` fajlove stavi u `DH0:Fonts/`. Jako i kurziv se prave od običnih slova fonta |
| Stilovi | Prva lista na traci (*Tekst, Naslov, Naslov 1 do 3, Citat, Napomena, Kod*) menja ceo pasus, ili svaki obeležen. Skup na dnu liste (*Klasično, Knjiga, Savremeno, Pisaća mašina, Srbija*) menja ceo dokument odjednom |
| Pasusi | Četiri dugmeta poravnanja; dugme za pasus (pored slike) ima prored, razmak pre i posle, uvlake i novu stranu. Na lenjiru vuci trouglove za uvlake; klik na lenjir stavlja tabulator, povuci ga dole da ga skineš. Kod obostranog poravnanja reči se dele po srpskim pravilima |
| Tabele | Dugme za tabelu otvara mrežu: klikni koliko polja. Tab ide u sledeće polje, a iz poslednjeg pravi nov red. U tabeli isto dugme ima redove, kolone, spajanje polja i ivice; crtu između dve kolone vuci mišem |
| Slike | Dugme za sliku traži fajl (PNG, JPEG ili QOI, `DH0:Pictures/macka.jpg`). Klikni sliku pa vuci ugao; isto dugme ima levo, desno, u redu i potpis |
| Strana | Dugme sa listom: A4, A5 ili Letter, uspravno ili položeno, margine, zaglavlje i podnožje (otvara ga i dupli klik na zaglavlje). `{page}`, `{pages}` i `{title}` se popune same; crta `\|` deli levo, sredinu i desno |
| Uvećanje i brojanje | Dole desno je uvećanje, isto rade Ctrl i točkić. Dole levo su strana i broj reči; klik otvara brojanje znakova i pasusa |
| Linkovi | Obeleži reči, Ctrl+K, upiši adresu, Enter. Na linku statusni red pokazuje adresu, a Ctrl+K je menja (prazna adresa skida link) |
| Kretanje | Strelice, Home, End; Ctrl+Home i Ctrl+End na početak i kraj; točkić miša pomera tekst |
| Vidi oznake | F5 do *Oznaka*: sam tekst fajla. Tamo su oznake skrivene u svakom redu osim onog sa kursorom |
| Čuvanje | Ctrl+S, ili Esc, koji čuva izmene i zatvara prozor. Obična beleška ostaje `.md`. Čim dobije font, boju ili svoju stranu, čuva se kao `.odt` pored nje, a beleška ostaje kakva je bila; Pero to kaže. Fajl `.docx` ostaje `.docx` |
| Otvori Word ili LibreOffice dokument | Dupli klik na njega, `OTVORI pismo.docx` ili `PERO OTVORI pismo.docx` (i `.odt`): fontovi, boje, tabele i slike dolaze sa njim. Slike stoje u fascikli `pismo.files/` pored njega dok ga menjaš; pri čuvanju se vraćaju |
| Napravi Word ili LibreOffice fajl od beleške | Dugme Izvoz (Ctrl+E), F4 (*Kao…*) sa imenom na `.docx` ili `.odt`, ili `PERO SACUVAJ beleska.md AS DOCX` |
| PDF, e-knjiga ili veb strana | Dugme Izvoz, ili `PERO IZVEZI pismo.odt PDF` (ili `EPUB`, `HTML`). PDF izgleda kao stranica, nosi svoje fontove, a reči u njemu mogu da se traže |
| Štampa | Izvoz › *Štampa*, sa pregledom: izaberi strane, pa PDF ili posao za LaserJet (`.pcl`, 300 ili 600 tačaka). Neo još ne šalje posao štampaču sam |
| Brzo pisanje bez imena | `PERO PIŠI <tekst>`: čuva se u `DH0:Documents/`, ime iz prvog reda |
| Službeni dopis, pošta, link za mapu | `PERO DOPIS`, `PERO MAIL … TO …`, `PERO MAP <fajl> "<mesto>"` |

## Referenca

| Naredba ili taster | Šta radi |
| --- | --- |
| `PERO OTVORI <fajl> [PAGE\|DRAFT\|MARKS]` (EN `QUILL OPEN`) | prozor za pisanje, u jednom od tri prikaza |
| `MENU SET QUILLVIEW PAGE\|DRAFT\|OFF` | kako Pero otvara dokumente (OFF: oznake); i Podešavanja › Jezik i tastatura › *Pero prikazuje*, a ispod su skup stilova i lenjir (cm ili inči) |
| `PERO FONTOVI`, `PERO FONT <fajl> "PT Serif" 12` | koji fontovi postoje; font teksta u dokumentu |
| `PERO STIL <fajl> H1 size=20 color=#2040a0 .b` | jedan stil u dokumentu; `PERO STIL <fajl>` ih ispisuje |
| `PERO STIL <fajl> SET BOOK`, `PERO STIL DEFAULT BOOK` | skup za ovaj dokument, i za nove |
| `PERO STRANA <fajl> A4 POLOZENO MARGINE 2.5 ZAGLAVLJE "a \| b \| c"` | papir, margine u cm, zaglavlje; PODNOZJE isto tako |
| `PERO TABELA <fajl> 3x4` | tabela na kraju |
| `PERO BROJI <fajl>` | strane, reči, znakovi, pasusi |
| `QUILL STATS [<fajl>]` (`PERO STANJE`), Neo BASIC `QUILLSTATS "<fajl>"` | koliki je dokument i koliko Peru treba da ga otvori; bez fajla, knjiga od 300 strana napravljena za merenje |
| F9, ili desni klik › *Sve komande…* | komandna linija: 24 komande, svaka po slovu; rade i strelice i Enter, a red ispod kaže šta komanda radi i šta se dalje kuca. F2 sklanja taj red, Esc zatvara |
| F9, C (*Prečice*) | tasteri koje znaš: 1 *Neo*, 2 *Word*, 3 *WordPerfect*, 4 *QL Quill*. Enter na redu, pa taster koji pritisneš radi tu radnju; Delete skida tvoj taster. Pero pita za skup jednom, u redu na dnu |
| `QUILL KEYS NEO\|WORD\|WP\|QL` (`PERO TASTERI`), Neo BASIC `QUILLKEYS "WP"`, Prefs › Jezik i tastatura › *Pero: tasteri kao u* | isti izbor |
| `QUILL KEYS LIST`, `QUILL KEYS SET ctrl+d=footnote`, `QUILL KEYS CLEAR` | svi tasteri i radnje; jedan tvoj taster (čuva se u `DH0:quillkeys.txt`); bez tvojih |
| brzi ispravljač, dok kucaš | `"a"` postaje „a“ (ili “a”), `--` crta, `...` tri tačke, `(c)` ©, `->` strelica; veliko slovo posle tačke; česte greške (`nebi` → `ne bi`, `neznam` → `ne znam`; u pitanju koje tako počinje, `dali` → `da li`). Poruka na dnu kaže šta je promenjeno; Ctrl+U vraća samo ispravku. U kodu se ništa ne ispravlja |
| F9, U (*Autoispravka*) | isključi sve ili jedno pravilo, izaberi navodnike (Tab), dodaj svoj par: pogrešna reč, razmak, ispravne reči, Enter. Delete briše par |
| `QUILL FIX ON\|OFF\|LIST`, `QUILL FIX ADD nebi ne bi`, `REMOVE nebi`, `DASHES OFF`, `QUOTES SR\|EN`, `TRY "a -- b"` (`PERO ISPRAVLJAC`), Neo BASIC `QUILLFIX 0`, Prefs › Jezik i tastatura › *Pero: brzi ispravljač* | isto; tvoji parovi su u `DH0:quillfix.txt`, a `dali = dali` ostavlja reč na miru |
| `;;ime` i razmak, ili F9, 5 | fraza: gotov tekst pod imenom. Već postoje: `;;postovani`, `;;pozdrav`, `;;danas` (datum), `;;dear`, `;;regards`, `;;today`. Obeleži svoj tekst, F9, 5, ukucaj ime, Enter: sačuvano. U listi slovo vodi na sledeću koja njime počinje, Delete tvoju stavlja u Korpu |
| `QUILL PHRASE LIST`, `QUILL PHRASE ADD tel "011 123"`, `ADD potpis FROM ram:p.md`, `SHOW tel`, `DELETE tel` (`PERO FRAZA`) | isto; fraze su Markdown fajlovi u `DH0:Phrases/`, a `[DATUM]` u njima postaje današnji datum |
| desni klik na englesku reč › *Sinonimi (engleski)…*, ili F9, 6 (Shift+F7 u skupu Word) | druge reči istog značenja; Enter ili klik stavlja jednu na mesto reči, u istom obliku i sa istim velikim slovom. Rečnik je samo engleski; srpski je u planu za 1.1 |
| `SYNONYM quick` (`SINONIM`), Neo BASIC `SYNONYM$("quick")` | iste reči u Neo DOS-u |
| F11, ili F9, 7 (*Režim pisanja*) | strana preko celog ekrana; red koji pišeš ostaje u sredini, ostali pasusi blede, a obaveštenja čekaju (Fokus). U tihom redu na dnu klik menja zvuk pisaće mašine, papir (beli, krem, noć), bleđenje i cilj reči za danas. F11 ili Esc vraća prozor kakav je bio |
| `QUILL WRITE MODE pismo.odt`, `ON\|OFF`, `SOUND ON`, `PAPER WHITE\|CREAM\|NIGHT`, `FADE OFF\|LIGHT\|STRONG`, `GOAL 500` (`PERO PISI REZIM`), Neo BASIC `QUILLWRITE 1`, Prefs › Jezik i tastatura | isto; `ON` znači da se Pero uvek otvara tako. Cilj samo broji reči: bez nizova i podsećanja |
| F9, 8 (*Makro*) | snimi šta radiš: Enter na *Snimi nov makro*, radi, pa crveno *REC* (ili F9, 8) i ime. U listi Enter pušta makro, T mu daje taster, Delete ga stavlja u Korpu. Pamte se tasteri i ono što izabereš u listama (font, stil, tabela); mesto koje klikneš mišem se ne pamti, pa po tekstu idi strelicama |
| `QUILL MACRO LIST`, `SHOW ime`, `PLAY ime pismo.md`, `RECORD ime pismo.md`, `KEY ime ctrl+m`, `DELETE ime` (`PERO MAKRO`) | isto. Makro je Neo BASIC program `DH0:Macros/ime.bas`, pa može da se menja i da dobije petlju |
| `ADDRESS QUILL "bold"` u Neo BASIC-u | jedna naredba za Pero: svaka radnja iz `QUILL KEYS LIST`, `type tekst`, `enter`, `go right 3`, `mark wordright`, `font Inter`, `size 14`, `colour #c00020`, `style Heading 1`, `table 3x4`, `phrase pozdrav`, `open drugi.md` |
| Alt+F3, ili desni klik › *Prikaži oznake ispod strane* | traka ispod strane sa obojenom oznakom za svaki format, `Podebljano`, `Sredina`, `Veličina 16`. Klikni oznaku ili idi do nje strelicama (gore i dole: drugi pasus): Delete je briše a reči ostaju, Enter ili drugi klik otvara listu koja je menja, Esc vraća u tekst. Još jednom Alt+F3, ili ×, zatvara traku |
| `QUILL CODES ON\|OFF` (`PERO OZNAKE`), Neo BASIC `QUILLCODES 1`, Prefs › Jezik i tastatura › *Pero: oznake ispod* | Pero se otvara sa trakom ili bez nje |
| `QUILL CODES <fajl>` | ispisuje tekst sa oznakama |
| Desni klik › *Svojstva…*, ili klik na broj reči | strane, reči, znakovi, pasusi, vreme čitanja, veličina i koliko je trajalo otvaranje |
| `PERO STAMPAJ <fajl> [STRANE 1-3] [600] [U <f.pcl>]` | posao za PCL štampač |
| `PERO SABLONI`, `QUILL NEW TEMPLATE dopis [<fajl>]` | šabloni, i dokument iz šablona |
| `PERO SACUVAJ <fajl> AS ODT\|DOCX\|MD\|TEMPLATE [<ime>]` | dokument u drugoj vrsti, ili kao tvoj šablon |
| `PERO ODSTAMPANO <fajl>` (EN `QUILL PRINTED`) | šta je na strani: naslovi, pasusi, stavke, tabele, slike, visina, i koliko delova Pero ne poznaje |
| `PERO NEW <fajl>` | nov prazan dokument |
| `PERO VIEW <fajl>` | Markdown prikazan u Neo DOS-u |
| `PERO MODE <fajl> TEXT\|MARKDOWN\|HTML` | dokument u drugom režimu (nov fajl pored) |
| `PERO IZVEZI <fajl> HTML\|EPUB\|PDF\|DOCX\|ODT [TO <izlaz>]` | izvozi |
| `PRETVORI <fajl.docx\|fajl.odt> U MD\|TXT\|HTML\|DOCX\|ODT\|CYR\|LAT` | Word ili LibreOffice dokument u drugu vrstu (`PRETVORI <fajl>` ih nabraja) |
| `PRETVORI <fajl.md> U DOCX\|ODT` | beleška kao Word ili LibreOffice dokument |
| `PERO DOPIS`, `MAIL`, `MAP`, `PIŠI` | dopis, `.eml`, link za mapu, brzo pisanje |
| Strelice, Home, End | kursor |
| Ctrl+Home, Ctrl+End | početak i kraj dokumenta |
| Backspace, Delete | brišu slovo pre i posle kursora; na početku stavke ili naslova Backspace prvo pravi običan tekst, pa ga spaja sa onim iznad |
| Page Up, Page Down | strana gore, strana dole |
| F5 | stranica, nacrt, oznake |
| F6, pa levo i desno, Enter | hoda po traci stilova bez miša; Esc izlazi |
| Tab, Shift+Tab | sledeće i prethodno polje tabele; stavka dublje i nazad; drugde četiri razmaka |
| HTML koji Pero ne poznaje | skripte, video, obrasci i komentari ostaju u fajlu kakvi jesu i vide se kao siv okvir |
| Ctrl+S / Esc | čuva / čuva i zatvara |
| Dugmad gore | Otvori, Sačuvaj (svetli dok ima šta da se sačuva), Kao…, B, Link, Znak, Nađi, Izvoz, Vrati, Ponovi, ?: svako radi isto što i njegov taster, pa Pero radi i samo mišem |
| F3 ili *Otvori* | dokumenti iz fascikle fajla (.md, .txt, .html, .docx, .odt) u okviru; klik ili Enter otvara jedan u istom prozoru (otvoreni se prvo sačuva), Esc odustaje |
| F4 ili *Kao…* | ime za kucanje (ponuđeno: ime sa *-kopija*); Enter čuva tekst tamo (bez tačke dobija `.md`) i nastavlja u novom fajlu; stari fajl ostaje kakav je bio |
| F1 | tasteri, u okviru u prozoru; bilo koji taster ga zatvara |
| Shift+strelice, Ctrl+A | označi, označi sve (kucanje zamenjuje označeno) |
| Ctrl+C, Ctrl+X, Ctrl+V | kopiraj, iseci, nalepi (sistemska ostava, ista kao u Neo DOS-u); bez oznake Ctrl+C kopira red |
| Ctrl+U, Ctrl+R | poništi, vrati (šest koraka; niz kucanja je jedan korak). Ne Ctrl+Z ni Ctrl+Y: Z i Y menjaju mesto između srpske i engleske tastature |
| Ctrl+T | ubacuje sadržaj od naslova kod kursora (Markdown linkovi) |
| Ctrl+N | fusnota: oznaka [^1] kod kursora, njen red na kraju teksta, kursor tamo |
| Ctrl+P | birač znakova: „ ” – — … € № ° × ©, taster 1 do 0 ubacuje jedan, Esc zatvara |
| F7 | ispravlja reč kod kursora kad je podvučena crvenim tačkicama (poznata greška u pisanju, SPELL LIST ih pokazuje) |
| F8 | pomoć uz ovaj tekst, bez modela: kartica pored njega sa ključnim rečenicama izabranim iz teksta, datumima (klik stavlja u Danas), srodnim fajlovima i sledećim korakom |
| Desni klik (ili taster Menu, Shift+F10) | meni za mesto klika: Ispravi ovu reč (samo na reči sa crvenim tačkicama), Iseci i Kopiraj (samo sa izborom), Nalepi, Izaberi sve, Podebljano, Link, Znak…, Fusnota, Sadržaj, Nađi…, Vrati, Pomoć. Svaka stavka pokazuje svoj taster; posivljene ovde ne rade. Strelice i Enter biraju, Esc zatvara |
| Ctrl+F, Ctrl+G | traži (kucaj, Enter za sledeće, Esc završava), sledeće |
| U redu za traženje: Tab, Enter, Ctrl+A | Tab ide na *Zameni sa*; Enter zamenjuje nađeno i traži sledeće; Ctrl+A menja sve (jedan korak za poništavanje) |
| Ctrl+Levo, Ctrl+Desno | reč nazad, reč napred |
| Klik, Shift+klik | kursor gde klikneš; sa Shift-om označava do tog mesta |
| Neo meni › Programi › *Pero (piši)* | otvara `DH0:Documents/Beleska.md` u prozoru |
| Ctrl+E | okvir Izvoz: PDF, Word, LibreOffice, EPUB, HTML, Štampa |
| Ctrl+O | naslovi u okviru; strelice biraju, Enter ide tamo |
| Ctrl+B, Ctrl+I, Ctrl+K | jako, kurziv, link (u prikazu oznaka Ctrl+K stavlja `[` `]()` sa kursorom gde ide adresa) |
| `#`, `##`, `###` | naslov, podnaslov |
| `-` ili `*`, `>` | stavka, citat |
| `**jako**`, `[tekst](adresa)` | jako, link |

**Word i LibreOffice dokumenti.** Pero ih sam čita i piše, u Rust-u (`neo-office.library`), bez LibreOffice-a unutra. Šta čuva: naslove i stilove (i sa srpskim imenima, kao *Naslov 1*), fontove, veličine, boje, marker, poravnanje, razmake, uvlake, tabulatore, liste po nivoima, kućice za obaveze, linkove, citate, tabele sa spojenim poljima, slike sa veličinom i mestom, papir, margine, zaglavlje i podnožje. Šta ne čuva: komentare, okvire sa tekstom, kolone, praćene izmene (brisanja se izostavljaju, umetanja ostaju) i prave fusnote: tekst fusnote ide na kraj dokumenta, sa podignutim brojem. Kad dokument ima takve stvari, Pero pri otvaranju kaže koliko ih je i jednom sačuva original pored njega kao `<ime>.orig.docx` (ili `.orig.odt`). Ugledano na: PageBasics (BasicWorks, MorphOS 3.21, 2026), Pandoc-ovi čitači DOCX-a i ODT-a (Džon Makfarlan, 2006), Amiga datatipovi (1992). Za pun office: LibreOffice u Linux kutiji (koraci 1026, 1090, 1338).

**RTF i stari dokumenti.** `.rtf` (WordPad, TextEdit, Word od 1987, LibreOffice) otvara se i čuva kao `.docx`. Duplim klikom se otvaraju i stari dokumenti: QL Quill (`_doc`), WordStar 3 do 7, ProWrite, Amiga tekst (IFF FTXT), tekstovi sa kodovima za štampač, YUSCII; iz Wordworth-a i Final Writer-a dolaze samo reči. Takav dokument nastavlja kao `<ime>.odt` pored njega, a original se nikad ne menja. Šta je izostavljeno piše dole desno. *Podešavanja › Korisnik i profili › Formati dokumenata* (`FILTERS`, `FORMATI`) nabraja svaki format i uključuje ga i isključuje; `FILTERS TEST <fajl>` kaže šta bi pročitalo fajl. Svaki od ovih formata je mali program u `LIBS:filters/` koji dobija dokument i ništa drugo, ni disk ni mrežu; tvoji idu u `DH0:Filters/` (`FILTERS ADD <fajl.format>`). `QUILL EXPORT <fajl> RTF` i `CONVERT <fajl> TO RTF` pišu ga iz Neo DOS-a. Stari binarni Word `.doc` se još ne čita.

Granice za sada: jedan dokument do 4 MB teksta (oko 1.300 strana), Word ili LibreOffice fajl do 64 MB; duži se ne otvara, da se ništa iz njega ne izgubi; tekst ide pored slike samo kad ona stoji levo ili desno; prozor čeka kao dijalog (Neo DOS nastavlja kad se zatvori).

## Lekcija

`UCI PERO` (EN `LEARN QUILL`) ima pet koraka na vežbi `RAM:vezba.md`: naslov, dve stavke, jedna jaka reč, font i veličina (Pero napravi `.odt`), PDF. `UCI PERO PROVERI` gleda fajl i daje sledeći korak; poslednja kartica, *Ispod haube*, pokazuje isto iz Neo DOS-a. `UCI PERO PONOVO` kreće iz početka.

Ugledano na: Markdown (Džon Gruber, 2004), Word za Windows (Microsoft, 1991), Final Writer (Amiga, SoftWood, 1993), Wordworth (Amiga, Digita, 1991), Typora i Markdown uživo (2016), CygnusEd (Amiga, 1987), Apple Guide (1994).
