# Pero i tradicija procesora teksta (predlog, koraci 1660 do 1674)

*English: [QUILL-TRADITION.md](QUILL-TRADITION.md). Stanje: **predlog, 31. decembar 2026**, čeka vlasnika. Nastavlja [QUILL-WORD.sr.md](QUILL-WORD.sr.md) (koraci 1600 do 1613, „Pero kao mali Word“, 1600 do 1611 kodirani u rundi 100).*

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
