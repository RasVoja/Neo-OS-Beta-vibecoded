# Pero: priručnik

[English](QUILL.md)

Pero je program za pisanje: običan tekst (`.txt`), Markdown (`.md`) i HTML (`.html`), a sam otvara i čuva Word (`.docx`) i LibreOffice (`.odt`) dokumente (korak 766). Režim dolazi od imena fajla. Lako na vrhu: prozor za pisanje. Snaga ispod: isti fajl iz Neo DOS-a, njegov režim i izvozi.

U Neo DOS-u isto poglavlje daje `PRIRUCNIK PERO`; lekcija je `UCI PERO`; kratka pomoć je F1 u prozoru ili `HELP PERO`.

## Vodič za korisnika

| Zadatak | Kako |
| --- | --- |
| Nov dokument | `PERO OTVORI DH0:Documents/pismo.md`; fajl koji ne postoji nastaje pri čuvanju |
| Pisanje | Kucaj; Enter je nov red, Tab četiri razmaka. Srpska slova rade sa srpskim rasporedom tastature |
| Kretanje | Strelice, Home, End; točkić miša pomera tekst |
| Markdown bez oznaka | U svakom redu osim onog sa kursorom oznake se ne vide: naslovi u boji i podvučeni, stavke sa tačkom, citati sa crtom, **jako** i linkovi u boji isticanja |
| Čuvanje | Ctrl+S, ili Esc, koji čuva izmene i zatvara prozor |
| Otvori Word ili LibreOffice dokument | Dupli klik na njega, `OTVORI pismo.docx` ili `PERO OTVORI pismo.docx` (i `.odt`). Otvara se kao Markdown; Ctrl+S ga vraća u istu vrstu fajla, koju Word i LibreOffice otvaraju |
| Napravi Word ili LibreOffice fajl od beleške | `PERO IZVEZI beleska.md DOCX` (ili `ODT`), ili `PRETVORI beleska.md U DOCX`; u prozoru F4 (*Kao…*) sa imenom koje se završava na `.docx` ili `.odt` |
| PDF, e-knjiga ili veb strana | `PERO IZVEZI pismo.md PDF` (ili `EPUB`, `HTML`); PDF je A4, spreman za štampu |
| Brzo pisanje bez imena | `PERO PIŠI <tekst>`: čuva se u `DH0:Documents/`, ime iz prvog reda |
| Službeni dopis, pošta, link za mapu | `PERO DOPIS`, `PERO MAIL … TO …`, `PERO MAP <fajl> "<mesto>"` |

## Referenca

| Naredba ili taster | Šta radi |
| --- | --- |
| `PERO OTVORI <fajl>` (EN `QUILL OPEN`) | prozor za pisanje |
| `PERO NEW <fajl>` | nov prazan dokument |
| `PERO VIEW <fajl>` | Markdown prikazan u Neo DOS-u |
| `PERO MODE <fajl> TEXT\|MARKDOWN\|HTML` | dokument u drugom režimu (nov fajl pored) |
| `PERO IZVEZI <fajl> HTML\|EPUB\|PDF\|DOCX\|ODT [TO <izlaz>]` | izvozi |
| `PRETVORI <fajl.docx\|fajl.odt> U MD\|TXT\|HTML\|DOCX\|ODT\|CYR\|LAT` | Word ili LibreOffice dokument u drugu vrstu (`PRETVORI <fajl>` ih nabraja) |
| `PRETVORI <fajl.md> U DOCX\|ODT` | beleška kao Word ili LibreOffice dokument |
| `PERO DOPIS`, `MAIL`, `MAP`, `PIŠI` | dopis, `.eml`, link za mapu, brzo pisanje |
| Strelice, Home, End | kursor |
| Backspace | briše slovo pre kursora |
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
| Desni klik (ili taster Menu, Shift+F10) | meni za mesto klika: Ispravi ovu reč (samo na reči sa crvenim tačkicama), Iseci i Kopiraj (samo sa izborom), Nalepi, Izaberi sve, Podebljano, Link, Znak…, Fusnota, Sadržaj, Nađi…, Vrati, Pomoć. Svaka stavka pokazuje svoj taster; posivljene ovde ne rade. Strelice i Enter biraju, Esc zatvara |
| Ctrl+F, Ctrl+G | traži (kucaj, Enter za sledeće, Esc završava), sledeće |
| U redu za traženje: Tab, Enter, Ctrl+A | Tab ide na *Zameni sa*; Enter zamenjuje nađeno i traži sledeće; Ctrl+A menja sve (jedan korak za poništavanje) |
| Ctrl+Levo, Ctrl+Desno | reč nazad, reč napred |
| Klik, Shift+klik | kursor gde klikneš; sa Shift-om označava do tog mesta |
| Neo meni › Programi › *Pero (piši)* | otvara `DH0:Documents/Beleska.md` u prozoru |
| Ctrl+E, pa P, E ili H | čuva, pa izvozi u PDF, EPUB ili HTML pored fajla |
| Ctrl+O | naslovi u okviru; strelice biraju, Enter ide tamo |
| Ctrl+B, Ctrl+K | stavlja `**` oko označenog (jako), ili `[` `]()` (link, kursor u zagradi za adresu) |
| `#`, `##`, `###` | naslov, podnaslov |
| `-` ili `*`, `>` | stavka, citat |
| `**jako**`, `[tekst](adresa)` | jako, link |

**Word i LibreOffice dokumenti.** Pero ih sam čita i piše, u Rust-u (`neo-office.library`), bez LibreOffice-a unutra. Šta čuva: naslove (i iz stilova sa srpskim imenima, kao *Naslov 1*), pasuse, prelome reda, tabove, **jako**, *iskošeno*, tekst jednake širine, linkove, liste sa tačkama i brojevima po nivoima, citate i tabele. Šta ne čuva u tekstu: slike, fusnote, komentare, okvire sa tekstom, prelom strane, fontove i boje. Kad dokument ima takve stvari, Pero pri otvaranju kaže koliko ih je i jednom sačuva original pored njega kao `<ime>.orig.docx` (ili `.orig.odt`), pa čuvanje nikad zauvek ne izgubi sliku. Praćena brisanja se izostavljaju, umetanja ostaju. Pero piše A4 strane sa marginama od 2,5 cm, jezik srpski (latinica). Inspirisano: PageBasics (BasicWorks, MorphOS 3.21, 2026), Pandoc-ovi čitači DOCX-a i ODT-a (John MacFarlane, 2006), Amiga datatipovi (1992). Za pun office sa slikama i prelomom: LibreOffice u Linux kutiji (koraci 1026, 1090, 1338).

Granice za sada: jedan dokument do 46 KiB teksta u prozoru, Word ili LibreOffice fajl do 2 MB; RTF dolazi sledeći; prozor čeka kao dijalog (Neo DOS nastavlja kad se zatvori).

## Lekcija

`UCI PERO` (EN `LEARN QUILL`) ima četiri koraka na vežbi `RAM:vezba.md`: naslov, dve stavke, jedna jaka reč, PDF. `UCI PERO PROVERI` gleda fajl i daje sledeći korak; poslednja kartica, *Ispod haube*, pokazuje isto iz Neo DOS-a. `UCI PERO PONOVO` kreće iz početka.

Ugledano na: Markdown (Džon Gruber, 2004), Typora i Markdown uživo (2016), CygnusEd (Amiga, 1987), Apple Guide (1994).
