# Pero i tradicija procesora teksta (koraci 1660 do 1674 i 1675 do 1691)

*English: [QUILL-TRADITION.md](QUILL-TRADITION.md). Stanje: koraci 1660 do 1674 **usvojeni 31. decembra 2026 kao prioritet za kodiranje** (vlasnik: *„Ubaci kao prioritet u raspored za kodiranje”*), upisani u ROADMAP-1.0; odeljci 5 do 7 (koraci 1675 do 1691) **usvojeni sa istim prioritetom** iste večeri (*„Usvoji sve, isti prioritet”*). Nastavlja [QUILL-WORD.sr.md](QUILL-WORD.sr.md) (koraci 1600 do 1613, „Pero kao mali Word“, 1600 do 1611 kodirani u rundi 100).*

Vlasnik je pitao (31. decembar 2026): *„Kako Quill možemo da poboljšamo na tradiciji procesora teksta od QL Quill, preko WordPerfect, AmigaWriter, WordWorth do savremenih AbiWorda i drugih modernih WYSIWYG text editora koji su FLOSS?“*

Kratak odgovor: deo „mali Word“ (strana, fontovi, pasusi, stilovi, tabele, slike, zaglavlje i podnožje, pregled pred štampu, šabloni) već je planiran i uglavnom kodiran. Ono što stari programi još imaju a Pero nema je **karakter**: *Reveal Codes* iz WordPerfect-a, komandna linija sa uputstvima iz QL Quill-a, biblioteka fraza i govor iz Wordworth-a, filteri iz AmigaWriter-a, lakoća i dodaci iz AbiWord-a. Baš to bi od Pera napravilo *Neo* procesor teksta, a ne još jednu kopiju Word-a.

## 1. Šta je koji predak doneo i gde je Pero danas

| Program (platforma, godina) | Zbog čega su ga voleli | Pero danas (main, 31. dec 2026) | Šta fali |
| --- | --- | --- | --- |
| **Quill** (Psion, Sinclair QL, 1984) | kontrolna zona sa F1 pomoć, F2 uputstva uklj./isklj., F3 meni komandi na jedno slovo; statusne linije sa rečima, stranom i redom; masno i podvučeno na ekranu; *Import* iz Abacus-a i Archive-a | F1 pomoć, meniji, traka dugmadi, statusna traka (1610), prikaz strane (1601) | nema menija komandi sa tastature uz uputstva; nema živih podataka iz programa za tabele |
| **WordPerfect 5.1** (DOS, 1989) | čist plavi ekran; **Reveal Codes** (Alt+F3) pokazuje svaki skriveni kod i daje da ga obrišeš; makroi; cirkularna pisma; šablon F-tastera; u Jugoslaviji kancelarijski standard sa YU fontovima | prošireni Markdown ispod (`{.center}`, `[tekst]{size=16}`); F5 ume da pokaže sirove oznake u tekstu, ali ne kao kodove pored čiste strane; `MACRO RECORD` postoji u Neo DOS-u, ne u meniju Pera | Pokaži kodove; makroi iz Pera; otvaranje starih .wpd fajlova |
| **Wordworth** (Digita, Amiga, 1991 do 1998, v7) | AutoCorrect i Collins rečnik sinonima; **Librarian** gotovih fraza; statistika; sortiranje pasusa; govor koji čita tekst ili izgovara dok kucaš; ARexx makroi; stilovi; lozinka za dokument | podvlačenje pravopisa, `SPELL`, brojanje (1610), *Pročitaj naglas* preko `SPEAK`, `VAULT` za fascikle | AutoCorrect sa srpskim pravilima; sinonimi; biblioteka fraza; lozinka po dokumentu |
| **AmigaWriter** (Haage & Partner, Amiga, 1990-e, v2.2) | moderne kutije i lenjiri, oblačići pomoći, stilovi znaka/pasusa/strane/poglavlja koji se izvoze i uvoze, TrueType sa zamenom fontova, automatski sadržaj, **filteri za uvoz**, datatypes sistema | galerija stilova (1605), sadržaj (760), fontovi iz FONTS: (1602), DOCX/ODT u `neo-office.library` | formati kao dodaci (filteri) u LIBS:, izveštaj o zameni fontova |
| **AbiWord** (FLOSS, 1998 do danas, 3.0.8 u februaru 2026) | mali i brz; filteri kao dodaci (WordPerfect, mnogo formata); gramatika preko Link Grammar; zajednički rad preko TCP/XMPP; običan, veb i štampani prikaz | brz nativni program, DOCX/ODT/MD/HTML; tekst u baferu od 64 KB (`IN_MAX`, oko 30 strana) | veliki dokumenti; gramatika; pisanje zajedno |
| **LibreOffice Writer** (FLOSS, 2010, od StarWriter-a 1986) | Navigator, stilovi svuda, dopunjavanje reči, Math formule, Zotero citati, praćenje izmena | pregled (Ctrl+O), fusnote; praćenje izmena je 1612 (1.1) | formule; izvori i literatura |
| **FocusWriter** (FLOSS, 2008), **Ghostwriter** (FLOSS, 2014), **Zettlr** (FLOSS, 2017) | ceo ekran bez ometanja, red koji kucaš stoji u sredini, dnevni cilj, zvuk pisaće mašine; Markdown sa citatima (Pandoc) | lestvica Mirno/Fokus (1484), sat za rad i pauzu (1583) | režim pisanja u samom Peru |
| **libwpd / libwps / libmwaw** (FLOSS, Document Liberation Project, 2002 do danas) | otvaraju WordPerfect, MS Works i desetine starih Mac formata | CHARSETCONVERT za YUSCII i stare kodne strane | stari dokumenti u svojim formatima |

Izvori za činjenice: priručnik QL Quill-a (sinclairql.net), prikaz Wordworth 7 (Aminet), prikaz AmigaWriter 2.2 (IntuitionBase, 2012), članak o AbiWord-u (Wikipedia, izdanje 3.0.8, 18. februar 2026), spisak jezika LanguageTool-a (dev.languagetool.org: **srpski ne postoji**).

## 2. Predloženi koraci

Svaki korak ima stavku u meniju ili prozor (GUI pravilo od 18. decembra 2026), istu funkciju u Neo DOS-u i Neo BASIC-u, i ulazi u padajući meni Pera i *Više opcija…*. Nema novog programa: sve raste u Peru. Nove prečice izbegavaju Z i Y (pravilo od 21. decembra 2026). Pero već koristi F1, F3 do F8 i Shift+F10, pa su novi tasteri Alt+F3, F9 i F11 (provereno u `quillwin.rs` 31. decembra 2026).

| Korak | Krajnji korisnik (na vrhu) | Prilagođavanje (ispod) | DOS / BASIC | Inspirisano (izvor, platforma, godina) | Verzija | Veličina |
| --- | --- | --- | --- | --- | --- | --- |
| 1660 | **Veliki dokumenti, i dalje brzo**: knjiga ili diplomski od 300 strana otvara se za manje od sekunde i kuca se bez kašnjenja; današnja granica od oko 30 strana nestaje | piece table (ili rope) u `neo-page`; red u budžetu brzine `scripts/speed-budget.txt` (919) | `QUILL OPEN fajl` isto; `QUILL STATS` pokazuje memoriju | QL Quill u 128 KB (1984); lakoća AbiWord-a (1998) | 1.0 | 2 č-m |
| 1661 | **Pokaži kodove**: Prikaz › *Pokaži kodove* (Alt+F3) otvara traku ispod strane, a strana ostaje čista (današnji F5 prikaz *oznake* meša ih u tekst); svaki format je mala obojena oznaka `[Masno]`, `[Centar]`, `[Naslov 1]`; obrišeš oznaku i formata nema; klik na oznaku je menja | oznake su prošireni Markdown, pa napredni korisnik može da ih menja kao tekst; boje prate temu; `QUILL CODES ON` | `QUILL CODES ON\|OFF` / `QUILLCODES 1` | WordPerfect 5.1 Reveal Codes (DOS, 1989) | 1.0 | 1,5 č-m |
| 1662 | **Komandna linija i setovi tastera**: F9 otvara meni komandi na jedno slovo na dnu (*S*nimi, *Š*tampaj, *N*ađi…) sa uputstvima šta da otkucaš (u setu QL Quill to je F3, a F2 gasi uputstva, kao na QL-u); pri prvom pokretanju pitanje koje tastere znaš: **Neo**, **Word**, **WordPerfect** ili **QL Quill** | mape tastera u `ENVARC:quill/keys/`, svoja mapa iz prozora *Tasteri…*; slova u meniju prate jezik (SR i EN) | `QUILL KEYS WORD\|WP\|QL\|NEO` | Psion Quill F3 meni komandi (Sinclair QL, 1984); WordPerfect šablon F-tastera (DOS, 1986) | 1.0 | 1 č-m |
| 1663 | **Brzi ispravljač**: dok kucaš, "…" postaje srpsko „…“ (ili englesko "…"), `--` crta, `(c)` ©, veliko slovo posle tačke, česte greške (`nebi` → `ne bi`, `dali` → `da li` u pitanju); svaka ispravka se poništava jednim Win+U | spisak u Alati › *Brzi ispravljač…* sa uklj./isklj. po pravilu, svoji parovi, ekavski/ijekavski iz `SPELL`; deli *Moje reči* (905) | `QUILL FIX LIST\|ADD a b\|OFF` | Wordworth AutoCorrect (Amiga, 1990-e); WordPerfect QuickCorrect (Windows, 1996) | 1.0 | 1 č-m |
| 1664 | **Fraze i sinonimi**: *Fraze* čuvaju tvoj gotov tekst (adresa, *S poštovanjem*, tekući račun, potpis) na jedan klik ili `;;ime`; desni klik na reč › *Sinonimi* | fraze u `ENVARC:quill/phrases/`, i iz šablona (1611); engleski sinonimi iz slobodnih podataka MyThes/WordNet; srpski rečnik sinonima ne postoji kao slobodan podatak, pa Neo pravi mali (latinica i ćirilica) i nudi ga upstream | `QUILL PHRASE ADD\|USE ime`, `SYNONYM reč` | Wordworth Librarian i Collins sinonimi (Amiga, 1990-e); WordPerfect sinonimi (1989) | 1.0 (fraze, EN) + 1.1 (SR sinonimi) | 1 + 1,5 č-m |
| 1665 | **Za pisaćom mašinom** (režim pisanja): jedan taster (F11 u Peru) daje stranu preko celog ekrana, red koji kucaš stoji u sredini, ostali pasusi blede; po želji zvuk pisaće mašine iz zvučnog fonta izgleda; tih cilj reči za danas (bez nizova, pravilo 1593) | jačina bleđenja, boja papira, zvuk uklj./isklj., cilj; sam uključuje Fokus (1484) | `QUILL WRITE MODE [SOUND]` | FocusWriter (FLOSS, 2008); Ghostwriter Hemingway režim (FLOSS, 2014); pisaća mašina | 1.0 | 1 č-m |
| 1666 | **Makroi u Peru**: Alati › *Snimi makro* pamti šta radiš (nađi, formatiraj, ubaci frazu) i stavlja to na dugme ili taster; *Makroi…* ih nabraja | makro se čuva kao Neo BASIC program koji možeš da pročitaš i menjaš; Pero dobija port `ADDRESS quill` za skripte | `QUILL MACRO RECORD\|STOP\|PLAY ime` | WordPerfect makroi (DOS, 1986); Wordworth ARexx (Amiga, 1991) | 1.0 | 1 č-m |
| 1667 | **Formati kao dodaci**: Datoteka › *Otvori* i *Sačuvaj kao* nabrajaju svaki format koji sistem zna; RTF stiže kao prvi dodatak (otvoreni deo 766) | svaki format je filter u `LIBS:filters/` nad `neo-office.library`; nov format ne traži novo Pero; Podešavanja › *Formati dokumenata* ih pokazuju sa verzijama | `FILTERS` (kao LIBSTAT) | AmigaWriter filteri i Amiga datatypes (Amiga, 1992); AbiWord dodaci (1998) | 1.0 | 1 č-m |
| 1668 | **Stari dokumenti, naši**: dupli klik otvara QL Quill `_doc`, WordStar, Amiga IFF FTXT tekst, ProWrite i Wordworth tekst, i stare jugoslovenske tekstove u YUSCII-ju, sa naslovima i masnim slovima gde ih fajl ima | sopstveni čitači u Rust-u kao filteri (1667); šta ne može da se pročita navodi se, original se čuva | `QUILL OPEN star.doc` | sami ti programi; YUSCII (JUS I.B1.002, 1980-e) | 1.0 | 1,5 č-m |
| 1669 | **Stari dokumenti, njihovi**: WordPerfect (.wpd), MS Works (.wps), MacWrite, ClarisWorks i drugi stari kancelarijski fajlovi otvaraju se u Peru | libwpd, libwps i libmwaw (Document Liberation Project) u Linux kutiji preko `neo-bridge.library` (1080), rezultat kao ODT | `CONVERT star.wpd TO ODT` | Document Liberation Project (FLOSS, 2002 do danas) | 1.1 | 1,5 č-m |
| 1670 | **Živa tabela**: Ubaci › *Tabela iz Tablice* stavlja opseg iz Tablice (Abacus) u pismo; *Osveži* je menja kad se brojevi promene; grafikon dolazi kao slika | veza se čuva u ODT-u kao polje; osvežavanje pri otvaranju uklj./isklj. | `QUILL LINK tabela.csv A1:D9` | Psion Xchange (QL, 1984); OLE (Windows, 1990) | 1.1 | 1,5 č-m |
| 1671 | **Gramatika i stil**: druga, plava podvlaka za gramatiku i stil (ponovljene reči, predugačke rečenice, *da li* naspram *dali*, zarez pre *a* i *ali*), na srpskom i engleskom, bez mreže | engleski preko LanguageTool-a u Linux kutiji (opcioni paket); srpski LanguageTool nema, pa Neo piše svoj skup pravila u `neo-locale.library` i nudi ga upstream LanguageTool-u | `GRAMMAR fajl [FIX]` | AbiWord Link Grammar (2000-e); LanguageTool (FLOSS, 2003); Grammatik (DOS, 1981) | 1.1 | 3 č-m |
| 1672 | **Formule**: Ubaci › *Formula* sa dugmadima za razlomke, korene i stepene; na strani izgleda kao u udžbeniku; za školu i fakultet | kuca se kao `$x^2$` (LaTeX), čuva kao MathML u ODT-u i OMML u DOCX-u | `QUILL FORMULA "x^2"` | WordPerfect Equation Editor (1989); LibreOffice Math (2000); LaTeX (1984) | 1.1 | 2,5 č-m |
| 1673 | **Izvori i literatura**: Ubaci › *Izvor* čuva knjige i članke; spisak na kraju seminarskog pravi se sam, u stilu koji škola traži | CSL stilovi, uvoz BibTeX/CSL JSON, srpski stil (SRPS ISO 690) | `QUILL CITE ključ`, `QUILL BIB STYLE ime` | Zotero (FLOSS, 2006); Zettlr (FLOSS, 2017); Pandoc citeproc | 1.1 | 2 č-m |
| 1674 | **Pišemo zajedno**: dva Neo računara na istoj mreži menjaju isti dokument; svako ima svoju boju; samo uz izričito „da“ na obe strane (pravilo vlasnika od 10. decembra 2026) | preko BBBS/Hive, podrazumevano samo lokalna mreža | `QUILL SHARE ON` | AbiCollab (AbiWord, 2007); Gobby (FLOSS, 2005) | 1.2 | 3 č-m |

**Srpski aspekt**: WordPerfect 5.1 je bio kancelarijski program Jugoslavije devedesetih, pa 1661 i 1662 (WordPerfect tasteri i kodovi) govore celoj generaciji; YUSCII tekstovi (1668); srpski navodnici i tipične greške (1663); srpski rečnik sinonima i pravila gramatike kao poklon upstream (1664, 1671); citati po SRPS ISO 690 za srpske škole (1673).

## 3. Veličine

| Verzija | Koraci | Veličina |
| --- | --- | --- |
| 1.0 | 1660 do 1668 (1664 fraze i engleski deo) | **11 č-m** |
| 1.1 | 1664 srpski sinonimi, 1669 do 1673 | **12 č-m** |
| 1.2 | 1674 | **3 č-m** |
| Ukupno | 15 koraka | **26 č-m** |

Predloženi redosled: 1660 prvi (veliki dokumenti su danas stvarna granica), pa 1661 i 1662 (karakter Pera), 1663 i 1664, pa ostalo. Dolaze posle testa koraka 1600 do 1611 na WRX80.

## 4. Pitanja za vlasnika

| Pitanje | Predlog |
| --- | --- |
| Usvojiti svih 15 koraka? | Da, kako je gore |
| Podrazumevani set tastera pri prvom pokretanju | Neo, uz izbor ponuđen jednom |
| Pokaži kodove za svaki dokument ili samo formatirane | za svaki; za običnu belešku samo pokazuje naslove i liste |
| Zvuk pisaće mašine u režimu pisanja | podrazumevano isključen, jedan prekidač |

Brojevi 1660 do 1674 bili su slobodni u main-u i u otvorenim PR-ovima 31. decembra 2026 (1579 do 1629 drže druge niti, 1630 do 1646 Arena 22); proveriti ponovo pre upisa u roadmap.

## 5. Moderan izgled, kao današnji procesori teksta (koraci 1675 do 1682)

Vlasnik (31. decembar 2026, 21:18): *„Kako da poboljšamo izgled da bude sličan modernijim Word processorima?“* Danas Pero ima padajući meni, traku dugmadi i, od runde 100, belu stranu na sivom stolu. Moderni programi dodaju miran izgled **po poslu**: komande grupisane po onome što radiš, formatiranje sa strane, pomoć pored izbora. Amiga padajući meni ostaje (pravilo vlasnika od 3. decembra 2026); sve ispod je dodatni put, i svaki deo prati izgled OS-a, njegove boje i set ikona (pravila od 26. decembra 2026).

| Korak | Krajnji korisnik (na vrhu) | Prilagođavanje (ispod) | DOS / BASIC | Inspirisano (izvor, platforma, godina) | Verzija | Veličina |
| --- | --- | --- | --- | --- | --- | --- |
| 1675 | **Kartice umesto jedne duge trake**: jedan tanak red kartica (*Početna*, *Ubaci*, *Strana*, *Pregled*, *Prikaz*) sa velikim, jasnim dugmadima za komande tog posla; jedan klik je skuplja u jedan red; *Jednostavan* izgled (1118) zadržava današnju traku | koje kartice se vide, veličina dugmadi, tekst ispod ikona uklj./isklj.; kartice dolaze iz LUX radnji Pera (`neo-lux.library`), pa makro (1666) može na karticu | `QUILL BAR TABS\|STRIP\|OFF` | Microsoft Office Fluent ribbon (2007) i pojednostavljeni ribbon (2019); LibreOffice Notebookbar (FLOSS, 2016); ONLYOFFICE Docs (FLOSS, 2016) | 1.0 | 2 č-m |
| 1676 | **Panel za format sa strane**: Format › *Panel* (ili dugme) otvara bočni panel sa *Tekst*, *Pasus*, *Strana* i *Stilovi*; promena se odmah vidi na strani | panel levo ili desno, širina, zakačen ili klizni | `QUILL PANEL ON\|OFF LEFT\|RIGHT` | Apple Pages inspektor (2005); LibreOffice Sidebar (FLOSS, 2013) | 1.0 | 1,5 č-m |
| 1677 | **Mala traka na izboru**: izabereš reči i iznad njih se pojavi mala providna traka sa fontom, veličinom, masnim, kosim, bojom i linkom; nestaje ako nastaviš da kucaš | uklj./isklj., koja dugmad | `QUILL MINIBAR ON\|OFF` | Word 2007 mini traka; Google Docs (2006) | 1.0 | 0,75 č-m |
| 1678 | **Strana kao papir**: blaga senka ispod strane, glatki zum klizačem dole desno, glatko pomeranje, strane jedna pored druge kad je prozor širok, taman sto sa belom stranom ili cela tamna strana za noć | boja papira, boja stola, senka uklj./isklj. (prati profil efekata), *Noćni papir* | `QUILL ZOOM 120`, `QUILL PAPER NIGHT` | Word 2013 režimi čitanja i strane; Pages (2005); LibreOffice prikaz knjige (FLOSS) | 1.0 | 1 č-m |
| 1679 | **Navigacija sa strane**: levi panel sa *Naslovi* (prevučeš jedan i seli se celo poglavlje), *Strane* kao sličice i *Nađeno* (svaki pogodak pretrage u kontekstu) | koje liste, širina | `QUILL NAV HEADINGS\|PAGES\|FOUND` | Word 2010 navigacioni panel; LibreOffice Navigator (FLOSS); WordPerfect pregled (1989) | 1.0 | 1 č-m |
| 1680 | **Početni ekran**: Pero se otvara na *Novo* sa velikim slikama šablona (1611, 1591), *Skorašnje* sa slikom prve strane svakog i *Otvori*; jedan taster do prazne strane, a 1232 (piši bez čuvanja) ostaje | početni ekran uklj./isklj.; tvoji šabloni na vrhu | `QUILL START ON\|OFF` | Word 2013 početni ekran; LibreOffice Start Center (FLOSS, 2011) | 1.0 | 1 č-m |
| 1681 | **Vidi pre nego što izabereš**: držiš pokazivač nad stilom, fontom ili bojom i izabrani tekst to odmah pokaže, bez promene; četkica *Kopiraj format* prenosi format na drugi tekst | pregled uživo uklj./isklj. | `QUILL PREVIEW ON\|OFF`, `QUILL BRUSH` | Word 2007 pregled uživo; četkica za format (Word 6.0, 1993) | 1.0 | 0,75 č-m |
| 1682 | **Reci Peru šta da uradi**: Alt+Q otvara polje: otkucaš *margine*, *dve kolone* ili *numeracija*, srpski ili engleski, i komanda se otvara; nalazi i podešavanje u Podešavanjima | reči koje Pero zna dolaze iz njegovih LUX radnji i sinonima običnim rečima (982) | `QUILL DO "<reči>"` | Word 2016 *Tell me*; LibreOffice prozor komandi (FLOSS, 2021); Neo `DO` i Win+Space | 1.0 | 0,75 č-m |

**Krajnji korisnik**: manje skrivenih komandi, promena se odmah vidi, početak je slika onoga što možeš da napraviš. **Prilagođavanje**: kartice, panel, trake i pregled se svaki posebno isključuju; klasična traka i padajući meni ostaju. **Srpski aspekt**: Alt+Q razume srpske reči latinicom i ćirilicom (*margine*, *маргине*); šabloni na početnom ekranu počinju sa *dopis*, *seminarski* i *faktura*.

## 6. Fontovi: kako stojimo i šta da poboljšamo (koraci 1683 do 1688)

**Kako stojimo (main, 31. decembar 2026):**

| Mesto | Font danas | Problem |
| --- | --- | --- |
| Radni sto, meniji, naslovi prozora, prozori sa pitanjem, obaveštenja, natpisi ikona | ugrađeni bitmap fontovi: svakodnevni 8x16 (od DejaVu Sans Mono) i Neo System 0.1 (1397, od DejaVu Sans Bold) | jedna veličina, bez omekšavanja, fiksna širina, grubo na 1920x1080 i uz SCALE |
| Neo DOS | bitmap font 8x16 | za ljusku je u redu; ostaje |
| Strana Pera, PDF i štampa (1602) | 14 slobodnih TrueType/OpenType fontova u `FONTS:` (Noto Sans i Serif, PT Sans i Serif, Open Sans, Roboto, IBM Plex Sans, Inter, Carlito, Caladea, Fira Code, JetBrains Mono, Sysfont, ChiKareGo2) koje čita `neo-font.library` | samo obični rez svakog: masno i koso se prave od njega; nema kerninga; nema OpenType oblikovanja, pa srpski ćirilični kurzivni oblici (б, г, д, п, т, funkcija `locl`) se ne koriste |
| Fontovi za raspored DOCX-a | Carlito (za Calibri) i Caladea (za Cambria) idu uz sistem | DejaVu i Liberation (631, metrički blizanci Arial-a, Times New Roman-a i Courier New-a) još ne idu uz sistem, pa Word pismo u Arial-u ili Times-u može da pomeri redove |
| Retro izgledi | Sysfont i ChiKareGo2 | samo latinica; srpske verzije su korak 1406 |

| Korak | Krajnji korisnik (na vrhu) | Prilagođavanje (ispod) | DOS / BASIC | Inspirisano (izvor, platforma, godina) | Verzija | Veličina |
| --- | --- | --- | --- | --- | --- | --- |
| 1683 | **Glatka slova svuda**: meniji, naslovi prozora, dugmad, prozori sa pitanjem, obaveštenja, Traka i natpisi ikona crtaju se glatkim vektorskim fontom (podrazumevano Noto Sans; PT Sans i Inter po izboru), oštro na svakoj veličini SCALE | keš znakova u `neo-ui.library` nad `neo-font.library` (sivo omekšavanje, blago hintovanje za 96 do 110 dpi, bez obojenih ivica); red u budžetu brzine (919); bitmap fontovi ostaju za Neo DOS i retro izglede | `FONTS SYSTEM "Noto Sans" 10` | AmigaOS 3.5 TrueType preko ttf.library (1999); MorphOS (2000-e); FreeType (FLOSS, 1996) | 1.0 | 3 č-m |
| 1684 | **Svaki izgled ima svoje fontove**: Podešavanja › *Fontovi* sa četiri reda: *Sistem*, *Natpisi ikona*, *Dokumenti*, *Neo DOS*, svaki sa probom na srpskom i engleskom; izgled donosi svoj set (Klasični Mac: Neo srpski ChiKareGo iz 1406; Amiga izgledi: Neo font u duhu Amiga ekranskog fonta, koji crtamo mi; izgledi kao Windows: Noto Sans) | setovi fontova po izgledu u fajlu teme; jedan klizač *Veličina teksta* vezan za SCALE i EASIER | `FONTS SET ICONS "PT Sans" 9`, `LOOK FONTS` | Amiga Font Preferences (1985); KDE podešavanja fontova (FLOSS) | 1.0 | 1 č-m |
| 1685 | **Natpisi ikona čitljivi na svakoj pozadini**: blag taman ili svetao oreol iza slova izabran prema pozadini, dva reda pre nego što se ime skrati, skraćenje u sredini (`Seminarski…rad.odt`) da se kraj vidi | jačina oreola, 1 do 3 reda, pozadina natpisa kao na klasičnom Mac-u | `ICONS LABEL HALO\|BOX\|PLAIN` | natpisi Workbench 3.5 (1999); natpisi macOS Finder-a | 1.0 | 0,75 č-m |
| 1686 | **Pravo masno i koso, i Word fontovi**: masni, kosi i masni kosi rezovi Noto Sans i Serif, PT Sans i Serif, i porodice Liberation i DejaVu (završava 631), pa su slova u Peru i PDF-u prava, a Word fajl u Arial-u ili Times-u zadržava redove | fontovi spakovani kao `.z` na BOOT: kao danas; LICENCES.txt raste; `FONTS CHECK` navodi rezove koji fale | `FONTS LIST FAMILY` | Liberation (Red Hat, 2007); DejaVu (2004) | 1.0 | 1 č-m |
| 1687 | **Dobar slog**: parovi kerninga, ligature gde ih font ima (isključene u fontovima za kod), srpska ćirilična kurzivna slova u srpskom obliku, i lanac zamene, pa slovo ili emoji koji fali dolazi iz sledećeg fonta i nikad se ne vidi kao kvadratić | mali OpenType oblikovač u Rust-u (GSUB `locl`, `liga`, GPOS `kern`) bez alokacije, u `neo-font.library`; jezik iz pasusa (sr-Cyrl, sr-Latn, en) | `FONTS SHAPE <fajl> "текст"` | HarfBuzz (FLOSS, 2006); rustybuzz (FLOSS) | 1.0 | 2,5 č-m |
| 1688 | **Fontovi u Peru, prijateljski**: spisak fontova u grupama (*Serif*, *Sans*, *Mono*, *Retro*, *Moji*), svako ime u svom licu; Datoteka › *Fontovi u ovom dokumentu* kaže koji je font zamenjen kojim (Calibri → Carlito, Arial → Liberation Sans) i zašto; prevučeš .ttf na Pero ili Kabinet i instalira se u DH0:Fonts/; PDF nosi samo upotrebljena slova | grupe i omiljeni se menjaju; tabela zamena u `ENVARC:quill/fontmap` | `QUILL FONTS <fajl>` | zamena fontova u Word-u (1990-e); GNOME Font Viewer (FLOSS); zamena fontova u AmigaWriter-u (1990-e) | 1.0 | 1 č-m |

**Krajnji korisnik**: oštra, glatka slova u svakom prozoru, čitljiva imena ikona, Word pismo izgleda kao u Word-u. **Prilagođavanje**: četiri reda fontova, set fontova po izgledu, veličina teksta jednim klizačem. **Srpski aspekt**: srpski ćirilični kurzivni oblici (б, г, д, п, т) ispravni u svakom programu, što malo sistema radi podrazumevano; tekst probe je srpski pangram u oba pisma (*Gojazni đačić s biciklom drži hmelj i finu vatu u džepu nošnje*; *Фијуче ветар у шибљу, леди пасаже и куће иза њих и гунђа у оџацима*).

## 7. Poslovni grafikoni i jednostavni slajdovi (koraci 1689 do 1691)

Vlasnik je pitao može li Pero da dobije brze poslovne grafikone, recimo pitu (po uzoru na QL Easel i novije programe), i jednostavne slajdove kao PowerPoint, i ima li to smisla.

**Ima, u malom obliku, i uklapa se u pravilo „prvo razvij program, pa tek onda dodaj nov“.** Četiri Psion programa na QL-u delila su podatke (Easel je uzimao brojeve iz Abacus-a), a AbiWord već ima prikaz *Prezentacija*. Pun program za prezentacije (Stage, nad LibreOffice Impress-om, korak 1026) ostaje u 1.1 za teže slučajeve; Pero dobija ono što treba pismu, seminarskom ili kratkom izlaganju.

| Korak | Krajnji korisnik (na vrhu) | Prilagođavanje (ispod) | DOS / BASIC | Inspirisano (izvor, platforma, godina) | Verzija | Veličina |
| --- | --- | --- | --- | --- | --- | --- |
| 1689 | **Brzi grafikon**: Ubaci › *Grafikon*: izabereš pitu, trake, stubiće ili liniju, otkucaš nekoliko brojeva u malu tabelu (ili uzmeš opseg iz Tablice, 1670), i grafikon se pojavi u tekstu u bojama izgleda; dupli klik ga menja | `neo-chart.library` koju dele Pero, Tablica, DreamCatcher, Neo DOS i Neo BASIC; podaci ostaju u dokumentu (ODT tabela + slika; DOCX slika + tabela podataka), izvoz kao SVG i PNG | `CHART podaci.csv PIE TO grafikon.svg` / `CHART PIE "Plata",60,"Kirija",25,"Ostalo",15` | Psion Easel (Sinclair QL, 1984); Harvard Graphics (DOS, 1986); LibreOffice Chart (FLOSS) | 1.0 | 2 č-m |
| 1690 | **Slajdovi iz dokumenta u Peru**: Prikaz › *Prezentacija*: svaki Naslov 1 postaje slajd, tekst ispod njegove tačke, slika ispunjava svoj slajd; strelice idu napred, Dijana je pokazivač, beleške za govornika na drugom ekranu; PDF slajdova za nastavnika | izgled slajda iz izgleda OS-a (ili *običan*), 16:9 ili 4:3, prelazi nikakvi ili blagi (profil efekata), `---` za prelom slajda | `QUILL SHOW <fajl>` / `QUILLSHOW` | AbiWord prikaz Prezentacija (FLOSS); Scala Multimedia (Amiga, 1988); Pandoc slajdovi i Marp (FLOSS, 2018) | 1.0 | 1,5 č-m |
| 1691 | **Sačuvaj slajdove kao PowerPoint ili Impress**: isti slajdovi sačuvani kao PPTX ili ODP (naslovi, tačke, slike, beleške) da se otvore na školskom ili kancelarijskom računaru | u `neo-office.library` kao filteri (1667) | `QUILL SHOW <fajl> TO PPTX\|ODP` | Pandoc PPTX izlaz (FLOSS, 2018) | 1.1 | 1,5 č-m |

**Krajnji korisnik**: pita za kućni budžet ili izveštaj uz fakturu za minut, školsko izlaganje iz seminarskog koji si već napisao. **Prilagođavanje**: boje grafikona iz izgleda ili svoje, veličina slajda, prelazi, beleške. **Srpski aspekt**: dinari i srpski format brojeva (1.234,56) u grafikonima podrazumevano; šablon *Školska prezentacija*.

## 8. Veličine (koraci 1675 do 1691)

| Deo | Koraci | 1.0 | 1.1 |
| --- | --- | --- | --- |
| Moderan izgled | 1675 do 1682 | 8,75 č-m | — |
| Fontovi | 1683 do 1688 | 9,25 č-m | — |
| Grafikoni i slajdovi | 1689 do 1691 | 3,5 č-m | 1,5 č-m |
| Ukupno | 17 koraka | **21,5 č-m** | **1,5 č-m** |

Predloženi redosled, ako se usvoji sa istim prioritetom: 1683 (glatka slova, osnova za sve) i 1686, pa 1675 do 1678, pa 1687 i 1688, 1689 i 1690, pa ostalo.
