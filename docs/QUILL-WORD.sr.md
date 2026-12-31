# Pero kao mali Word (koraci 1600 do 1613)

*English: [QUILL-WORD.md](QUILL-WORD.md). Stanje: **vlasnik usvojio 31. decembra 2026** (opcija A za čuvanje). **Koraci 1600 do 1611 su kodirani** (runda 100, probano u virtuelnoj mašini, REAL-PC-TEST 4fz); 1612 i 1613 čekaju 1.1.*

![Pero na stranici](img/quill/quill-strana-sr.png)

**Šta je ispalo drugačije od plana:** fontovi su slobodni fontovi koji su već u sistemu (PT Serif, PT Sans, Noto, Open Sans, Roboto, IBM Plex, Inter, Carlito, Caladea i dva za kod) umesto DejaVu i Liberation, jer su svi već na disku; jako i kurziv se prave od običnih slova; beleška sa formatiranjem ide u ODT pored nje, bez pitanja; `PERO STAMPAJ` pravi PDF ili LaserJet fajl, a sam štampač čeka korake za štampu; fusnote idu u Word kao tekst na kraju sa podignutim brojem; slika se stavlja dugmetom, još ne prevlačenjem iz Fioke.

Vlasnik, posle testa S-184 (31. decembar 2026): *„Quill je u nivou Notepada, da li će dobiti napredniji prikaz? Ipak je planiran kao mini Word dok ne stigne Libre.“*

Odgovor je da. Pero (Quill) ostaje Neov sopstveni program (nije jezgro LibreOffice-a, vidi [FLOSS-APPS-PROPOSAL.sr.md](FLOSS-APPS-PROPOSAL.sr.md)), a sve dole ide u Pero, ne u novi program. LibreOffice sa Neo licem (koraci 1026 i 1090) ostaje u 1.1 za teške slučajeve.

## 1. Šta Pero ima danas (main, 31. decembar 2026)

| Oblast | Danas | Fali za mali Word |
| --- | --- | --- |
| Prozor | `PERO OTVORI`, traka dugmadi, meni, miš, F1 pomoć, `LEARN QUILL` | stranica na stolu, uvećanje, statusna traka |
| Izgled teksta | jedan sistemski font iste širine slova; naslovi u boji akcenta i podvučeni; podebljano se vidi kao boja; Markdown oznake vidljive u redu sa kursorom | pravi fontovi, veličine, pravo podebljano i kurziv, podvlačenje, boje, marker |
| Pasusi | naslovi, liste, citati, kod (iz Markdown-a) | poravnanje, prored, uvlačenje, razmak pre i posle, lenjir, tabulatori |
| Stilovi | samo ono što Markdown ima | galerija stilova (Običan, Naslov, Naslov 1 do 3, Citat, Napomena) koja odjednom menja svaki pasus tog stila |
| Uređivanje | izbor, ostava, poništi/vrati, nađi i zameni, skokovi po rečima, podvlačenje grešaka, tasteri za podebljano i link | — |
| Alati strane (760) | sadržaj, fusnote, birač simbola, pregled naslova (Ctrl+O) | zaglavlje i podnožje, brojevi strana, podešavanje strane |
| Tabele | čitaju se i pišu u DOCX/ODT i Markdown-u | crtaju se kao mreža i uređuju Tab-om, spajanje ćelija, širina kolone |
| Slike | prebrojane i čuvane u `.orig.docx`, ne prikazuju se | prikazane, postavljene, promenljive veličine, sa natpisom |
| Štampa | izvoz u PDF, EPUB, HTML | pregled pre štampe, štampa na štampač (708 do 711) |
| Formati | Markdown, HTML, tekst, DOCX, ODT; RTF ostaje | formatiranje koje Markdown ne može da drži |
| Već u planu | 1433 *Kako će se odštampati* (WYSIWYG, 3 č-m), 1232 piši bez snimanja, 1208 Scribus soba za prelom (1.1), 905 Moje reči (1.1) | sve iz odeljka 2 |

Korak 1433 učiće Pero da nacrta ono što Markdown već zna (podebljano, naslove, liste, tabele). Koraci dole vode Pero odatle do malog Word-a: prava stranica, fontovi, pasusi, stilovi, slike i štampa.

## 2. Predloženi koraci

| Korak | Krajnji korisnik | Napredni korisnik | Inspirisano | Verzija | Veličina |
| --- | --- | --- | --- | --- | --- |
| 1600 | **Pero pamti formatiranje**: fontovi, veličine, boje, poravnanje i stilovi ostaju posle snimanja; obična beleška ostaje običan Markdown, formatirano pismo se snima kao ODT (otvoreni standard) ili DOCX, Pero pita samo jednom | bogat model dokumenta u `neo-office.library`, zajednički sa čitačem DOCX/ODT; `PERO SNIMI KAO ODT\|DOCX\|MD`; Markdown čuva jednostavne atribute kao `{.center}` (Pandoc način) | Pandoc atributi (2014), ODF (OASIS, 2005), Wordworth-ov format (Amiga, Digita, 1991) | 1.0 | 2 č-m |
| 1601 | **Prikaz stranice** (*Na papiru*): pišeš na beloj A4 ili Letter stranici na sivom stolu, sa marginama, prelomima strana i brojem strane u uglu; uvećanje 100 %, širina strane, cela strana (Ctrl+točkić) | Prikaz › *Stranica* / *Nacrt* (današnji prikaz), `MENU SET QUILLVIEW PAGE`, `PERO OTVORI fajl PAGE` | prikaz strane u Word for Windows 2.0 (1991), Final Writer (Amiga, 1993), MacWrite (1984) | 1.0 | 2,5 č-m |
| 1602 | **Pravi fontovi**: DejaVu i Liberation (korak 631, latinica i ćirilica) u dokumentu, veličine 8 do 72, pravo podebljano i kurziv, podvučeno, precrtano, boja, marker, eksponent i indeks; spisak fontova pokazuje svako ime u njegovom fontu | crtanje proporcionalnog teksta u `neo-ui.library` iz FONTS:; `PERO FONT "Liberation Serif" 12`; fontovi ugrađeni u PDF izvoz | Amiga Compugraphic fontovi u Final Writer-u (1993), TrueType (Apple, 1991) | 1.0 | 3 č-m |
| 1603 | **Pasusi**: levo, centar, desno, obostrano; prored 1, 1,15, 1,5, 2; razmak pre i posle; uvlačenje prvog reda; obostrano poravnanje koristi srpsko rastavljanje reči na latinici i ćirilici | Format › *Pasus…* prozor sa dugmadima i klizačima (GUI princip); obrasci za rastavljanje u LIBS: (hyph_sr, Hunspell/TeX obrasci) | WordPerfect 5.1 (1989), TeX rastavljanje (1983) | 1.0 | 2 č-m |
| 1604 | **Lenjir**: lenjir iznad strane pokazuje margine i uvlačenja; vučeš ih mišem; klik postavlja tabulator | centimetri ili inči po lokalu; Prikaz › *Lenjir* uključi/isključi | Word 1.0 za Windows (1989), ProWrite (Amiga, 1987) | 1.0 | 1,5 č-m |
| 1605 | **Galerija stilova** (*Stilovi*): Običan, Naslov, Naslov 1 do 3, Citat, Napomena, Kod u traci iznad strane; promeniš stil jednom i svaki pasus tog stila prati; setovi stilova prate temu OS-a (pravilo vlasnika, 26. decembar 2026) | stilovi se preslikavaju u DOCX/ODT stilove u oba smera; `PERO STIL "Naslov 1" FONT … SIZE …`; setovi stilova u ENVARC:quill/styles | Word-ova galerija stilova (2007), Ami Pro listovi stilova (1988), Wordworth (1991) | 1.0 | 2 č-m |
| 1606 | **Tabele koje se uređuju**: Umetni › *Tabela* sa biračem mreže; Tab ide u sledeću ćeliju i na kraju dodaje red; dodaj ili ukloni redove i kolone iz menija desnog klika; spoji ćelije; vuci širinu kolone; tanke ivice ili bez ivica | tabele se čuvaju u ODT/DOCX/Markdown-u (pipe tabele kad stanu); `PERO TABELA 3x4` | tabele u Word-u 2.0 (1991), Pages (Apple, 2005) | 1.0 | 2 č-m |
| 1607 | **Slike u tekstu**: prevuci sliku iz Ormana ili Albuma u Pero; vidi se na mestu, menjaš joj veličinu za uglove, biraš *u redu* ili *pored teksta*, dodaješ natpis; slike iz DOCX i ODT se više ne gube | slike se čuvaju u DOCX/ODT, ili pored `.md` kao `ime.files/`; koristi NeoPhoto kod za isecanje i okretanje | Final Writer (1993), Word 6.0 (1993) | 1.0 | 2 č-m |
| 1608 | **Zaglavlje, podnožje i podešavanje strane**: dupli klik na vrh ili dno strane i pišeš zaglavlje ili podnožje; brojevi strana *Strana 3 od 10*; Datoteka › *Podešavanje strane* (A4/Letter/A5, uspravno ili položeno, margine) | odeljci sa sopstvenim podešavanjem; `PERO STRANA A4 USPRAVNO MARGINE 2,5` | Word 2.0 (1991), WordPerfect (1989) | 1.0 | 1,5 č-m |
| 1609 | **Pregled pre štampe i štampa**: Datoteka › *Štampaj* pokazuje strane kako će izaći, pa štampa na HP LaserJet (708 do 711) ili snima PDF | `PERO ŠTAMPAJ fajl [STRANE 1-3]`; isto crtanje kao prikaz stranice | Word for Windows (1989), Amiga Preferences štampač (1985) | 1.0 | 1 č-m |
| 1610 | **Statusna traka i brojanje**: dole strana 3 od 10, reči, slova, latinica ili ćirilica, uvećanje; klik na broj reči otvara *Brojanje* (reči, slova, vreme čitanja) | `PERO BROJ fajl` | statusna traka Word-a 97 (1997), MacWrite II (1988) | 1.0 | 0,5 č-m |
| 1611 | **Šabloni**: Datoteka › *Novo iz šablona*: pismo, službeni dopis (sa uobičajenim rasporedom), CV, seminarski rad (margine kako škole traže), faktura, pozivnica, recept; svoj dokument možeš da snimiš kao šablon | šabloni u WORK:Templates/ kao ODT; `PERO NOVO ŠABLON dopis` | čarobnjaci Word-a 6.0 (1993), Wordworth šabloni (1991) | 1.0 | 1 č-m |
| 1612 | **Izmene i komentari**: *Prati izmene* pokazuje šta je neko dodao i obrisao, svaku prihvatiš ili odbiješ; komentari stoje na margini strane kao beleške (proširuje komentare iz 760) | DOCX `w:ins`/`w:del` i ODT praćenje izmena čuvaju se u oba smera; `PERO IZMENE UKLJUČI\|PRIHVATI SVE` | praćenje izmena Word-a 97 (1997), WordPerfect redlining (1989) | 1.1 | 2,5 č-m |
| 1613 | **Kolone i cirkularna pisma**: dve ili tri kolone za školske novine; *Cirkularno pismo* popunjava imena iz Ljudi ili iz tabele Sheet | kolone se čuvaju u ODT/DOCX; `PERO SPOJI pismo.odt SA ljudi.csv` | cirkularna pisma Word-a 6.0 (1993), PageStream kolone (Amiga, 1986) | 1.1 | 1,5 č-m |

**Grafički izlaz za svaku opciju** (pravilo od 18. decembra 2026): svaki korak ima stavku menija, dugme ili prozor; komande Neo DOS-a i Neo BASIC-a su ista funkcija ispod, nikad jedini put. Svaka nova stavka ide u pull-down meni i u *Više opcija…* Pera.

**Srpski aspekt**: srpsko rastavljanje reči na oba pisma (1603), šabloni za službeni dopis i seminarski rad (1611), ćirilica u svakom fontu (1602), srpski navodnici „…“ i datum kao *31. decembar 2026.* u šablonima.

## 3. Veličine i redosled

| Verzija | Koraci | Veličina |
| --- | --- | --- |
| 1.0 | 1600 do 1611 | **21 č-m** |
| 1.1 | 1612, 1613 | **4 č-m** |
| Ukupno | 14 koraka | **25 č-m** |

Redosled u bloku 2 (*Pero do maksimuma*) redosleda kodiranja, posle 1433: 1600 (model), 1601 i 1602 (strana i fontovi), 1603 do 1605, pa 1606 do 1611. Blok 2 raste sa 15 na 36 č-m. **Prioritet** (vlasnik, 31. decembar 2026): 1600 do 1611 kodiraju se odmah posle prepravke Arene 22.

1602 traži fontove iz koraka 631 (DejaVu i Liberation); ako 631 još nije kodiran, kodira se zajedno sa 1602.

## 4. Izbor vlasnika (31. decembar 2026: A)

Kako Pero snima formatiran dokument (korak 1600):

| Opcija | Šta se dešava |
| --- | --- |
| **A (izabrano)** | Obične beleške ostaju Markdown; kad koristiš fontove, boje, poravnanje ili slike, Pero snima kao ODT (ili DOCX ako je fajl stigao kao DOCX) i kaže to jednom |
| B | Uvek Markdown, dodatno formatiranje kao `{…}` atributi; jednostavno, ali korisnici Word-a vide oznake u drugim programima |
| C | Uvek ODT; najsličnije Word-u, ali obične beleške više nisu čitljive u Neo DOS `TYPE` |
