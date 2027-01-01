# Pero (Quill): vodič i prednosti

*English: [QUILL-GUIDE.md](QUILL-GUIDE.md). Napisano 31. decembra 2026. Pun spisak tastera i komandi je u priručniku, [manual/QUILL.sr.md](manual/QUILL.sr.md); ovaj vodič govori u čemu je Quill dobar i kako da iz njega izvučete najviše. Promo tekst: [QUILL-PROMO.sr.md](QUILL-PROMO.sr.md).*

![Quill na strani](img/quill/quill-strana-sr.png)

Quill (SR *Pero*) je Neov sopstveni program za pisanje: mali tekst procesor koji sam otvara Word i LibreOffice dokumente, u Rust-u, bez LibreOffice-a unutra, a običnu belešku i dalje čuva kao običnu belešku. Lako na vrhu: bela strana za pisanje. Snaga ispod: isti fajl iz Neo DOS-a, njegovi stilovi, njegovi izvozi.

**Kako da čitate vodič.** Sve što je označeno sa **Danas** postoji u main-u i u ISO-ima od S-188 naovamo (koraci 1600 do 1611 kodirani u rundi 100, prozor za fajlove u rundi 107; probano u virtuelnoj mašini i na test računaru). Sve što je označeno sa **Plan** je usvojen korak roadmapa koji **još nije kodiran**; broj koraka je naveden. Ovaj vodič ne dodaje nijedan korak.

## 1. Quill za pet minuta (Danas)

| Hoćete da | Uradite ovo |
| --- | --- |
| Počnete da pišete | Neo meni › Programi › *Quill*, ili dugme **+** za šablon: pismo, dopis, biografija, seminarski rad, faktura, pozivnica, recept |
| Otvorite Word ili LibreOffice fajl | dupli klik na njega (i na USB stiku), ili F3: prozor sa svim diskovima levo |
| Uredite izgled | označite reči, izaberite font, veličinu, **B**, *I*, boju na kartici *Početak*; prva lista tamo je stil (*Naslov, Naslov 1 do 3*); set stilova (*Klasično, Knjiga, Savremeno, Pisaća mašina, Srbija*) menja ceo dokument |
| Vidite stranu kako će se odštampati | F5: *Stranica* (papir), *Nacrt* (brzo pisanje), *Oznake* (šta je stvarno u fajlu) |
| Pošaljete nekome | Ctrl+E: PDF, Word, LibreOffice, EPUB, HTML, Štampa |
| Snimite | Ctrl+S, ili Esc (snima i zatvara) |
| Nađete komandu | **Danas** (runda 124): Alt+Q, pa *margine*, *font 14* ili *zum 150*, Enter |
| Pokažete ga razredu | **Danas** (runda 124): *Prikaz › Slajdovi*: svaki Naslov 1 je slajd; PDF za nastavnika sa `QUILL SHOW <fajl> PDF` |
| Naučite ga | `UCI PERO`: pet koraka na kopiji za vežbu, poslednja kartica pokazuje isto iz Neo DOS-a; `UCI SLAJDOVI` |

**Preporuka za krajnjeg korisnika:** krenite od šablona i seta stilova *Srbija* ili *Klasično*; prebacite na *Nacrt* (F5) kad samo hoćete da zapišete reči, i vratite na *Stranicu* pre slanja.

## 2. Prednosti: šta Quill radi, a retko koji program za pisanje (Danas)

| # | Prednost | Šta to znači za vas | Srpski ugao | Preporuka za krajnjeg korisnika |
| --- | --- | --- | --- | --- |
| 1 | **Word i LibreOffice bez LibreOffice-a** | `.docx` i `.odt` se otvaraju i snimaju u samom Quill-u sa fontovima, bojama, tabelama, slikama, zaglavljem i podnožjem | razume srpska imena stilova, kao *Naslov 1*; dokumenti iz opštine, firme i škole otvaraju se kakvi jesu | Dupli klik na dokument sa posla ili iz škole; ako Quill kaže da je nešto izostavio (komentare, kolone), original je jednom sačuvan kao `<ime>.orig.docx`, njega vratite ako vam ti delovi trebaju |
| 2 | **Pošteno kaže šta ne može da sačuva** | pri otvaranju Quill prebroji ono što ne zna (komentare, okvire za tekst, praćene izmene) i kaže vam, umesto da to tiho izgubi | — | Pročitajte jedan red koji Quill pokaže pri otvaranju; on kaže da li je dokument bezbedno menjati u Quill-u |
| 3 | **Beleška ostaje beleška** | obična beleška ostaje Markdown, čitljiva u Neo DOS-u (`TYPE`) i u svakom editoru; tek kad dodate font, boju ili stranu, Quill pored nje čuva `.odt` i kaže to | — | Pišite brze beleške slobodno; ništa nije zaključano u jedan program |
| 4 | **Tri pogleda na isti fajl (F5)** | *Stranica* kao odštampano, *Nacrt* za brzinu, *Oznake* pokazuju šta je stvarno u fajlu (kao *Reveal codes* u WordPerfect-u) | — | Kad formatiranje uradi nešto čudno, pritiskajte F5 do *Oznaka* i pogledajte |
| 5 | **Srpski na strani** | poravnat tekst se deli na slogove po srpskim pravilima; fontovi sa latinicom i ćirilicom; „srpski navodnici” u biraču simbola (Ctrl+P); `CONVERT <fajl> TO CYR` ili `TO LAT` menja pismo | šabloni za dopis i seminarski rad, set stilova *Srbija*, datum kao *31. decembar 2026.* | Koristite obostrano poravnanje bez straha od ružnih rupa; za zvaničnu poštu krenite od šablona *Zvaničan dopis* |
| 6 | **Pomoć bez modela (F8)** | kartica pored teksta sa ključnim rečenicama, datumima iz teksta (klik ga stavlja u *Danas*), srodnim fajlovima i sledećim korakom; nema oblaka, nema AI, ništa ne napušta računar | nalazi srpske datume, kao *5. januara* | Pritisnite F8 na dugom pismu ili ugovoru da vidite rokove u njemu, i jednim klikom ih stavite u *Danas* |
| 7 | **Poništi na Ctrl+U, ponovi na Ctrl+R** | ne Z i Y, jer ta dva tastera menjaju mesto između srpske i engleske tastature | napravljeno za ljude koji svaki dan menjaju raspored | Naučite Ctrl+U jednom; na istom je mestu na svakom rasporedu |
| 8 | **Samo miš ili samo tastatura** | svako dugme ima taster; F6 i strelice prolaze kroz kartice i dugmad; desni klik daje meni za mesto na koje ste kliknuli | — | Prvo koristite dugmad, čitajte taster u meniju, i tasteri dođu sami |
| 9 | **Isti Quill u Neo DOS-u** | svaka funkcija je i komanda: `QUILL EXPORT pismo.odt PDF`, `QUILL COUNT`, `QUILL STYLE`, `QUILL PAGE A4 MARGINS 2.5`, `QUILL TABLE 3x4`; skripta može da napravi sto pisama | i srpska imena komandi (`PERO OTVORI`) | Ostavite ovo za kasnije; kad isto radite deseti put, tražite skriptu |
| 10 | **PDF koji izgleda kao strana** | PDF nosi svoje fontove i reči u njemu mogu da se traže; tu su i EPUB, HTML i posao za LaserJet štampač (`.pcl`) | — | Šaljite PDF ustanovama koje traže "fajl koji ne može da se menja"; `.docx` šaljite onima koji će ga menjati |
| 11 | **Brzo pisanje bez imena** | `QUILL WRITE <tekst>` čuva belešku u `DH0:Documents/`, sa imenom iz prvog reda; tu su i `QUILL LETTER`, `QUILL MAIL`, `QUILL MAP` | — | Koristite `QUILL WRITE` za misao koju hoćete da sačuvate za dve sekunde |
| 12 | **Privatno od početka** | nema naloga, nema oblaka, nema reklama; dokumenti su na vašem disku | — | Pravite rezervnu kopiju `DH0:Documents/` Vremeplovom; to je sve što Quill-u treba |

Inspired by: Word for Windows (Microsoft, PC, 1991), WordPerfect 5.1 *Reveal codes* (PC, 1989), Final Writer (SoftWood, Amiga, 1993), Wordworth (Digita, Amiga, 1991), Markdown (John Gruber, 2004), Typora (2016), PageBasics (BasicWorks, MorphOS, 2026), Pandoc (John MacFarlane, 2006), Amiga datatypes (Commodore, 1992).

## 3. Quill i DreamCatcher

DreamCatcher je središte u kome posao počinje i završava se. Ono što ga danas vezuje za Quill je malo; sama tabla je plan.

| Šta | Stanje | Kako radi | Srpski ugao | Preporuka za krajnjeg korisnika |
| --- | --- | --- | --- | --- |
| Brzo hvatanje, **Win+D** | **Danas** (korak 821) | Win+D bilo gde, otkucajte belešku; ide u DreamCatcher-ovo *Prijemno* (`DH0:dreamcatcher/inbox.md`), koje Quill otvara kao običnu belešku | `NOTE FIND casa` nalazi *čaša* i *Чаша* | Uhvatite ideju sa Win+D, razradite je kasnije u Quill-u |
| Datumi iz dokumenta u *Danas* | **Danas** (korak 1428) | F8 u Quill-u nabroji datume iz teksta; klik stavlja jedan u *Danas*; `ASSIST NOTES ADD` radi isto za beleške | nalazi datume napisane na srpski način (*5. januara*) | Koristite na pismima iz banke, škole ili opštine |
| Zadatak vezan za dokument | **Danas** | `DANAS DODAJ Pošalji izveštaj WITH DH0:Documents/izvestaj.odt`; `TODAY OPEN 1` otvara dokument | `DANAS DODAJ` | Svaki zadatak "napiši ovo" vežite za njegov fajl, da bude na jedan klik |
| Plan sa mape u Quill | **Plan** (DreamCatcher-ov deo koraka 174 do 189, red 7 redosleda kodiranja) | mapa uma postaje plan teksta; Quill ga otvara kao kostur dokumenta, sa naslovima na mestu | — | Kad stigne: isplanirajte seminarski na tabli, napišite ga u Quill-u |
| Naslovi nazad na tablu | **Plan** (isti koraci) | naslovi dokumenta vraćaju se na tablu kao čvorovi | — | Držite dug tekst i njegov plan usklađene |
| Pluta tabla u 2.5D Sobi | **Plan** (1248, deo za plutu) | Quill dokument je sveska na stolu Sobe, kartica na pluti | *Soba iz '85* sa Galaksijom | — |
| Mozak uči vaše pisanje | **Plan, 1.1** (816 do 831, 897, 905 *Moje reči*) | lokalna memorija, bez modela: vaše reči za proveru pravopisa, vaši uobičajeni šabloni; nikad ne menja program | srpska lista *Moje reči* | — |

## 4. Quill i LibreOffice

Quill **nije** napravljen na LibreOffice-u i ne treba mu. LibreOffice dolazi kasnije za teške slučajeve: velike tabele, prezentacije, dokumente sa praćenim izmenama i makroima.

| Šta | Stanje | Korak | Preporuka za krajnjeg korisnika |
| --- | --- | --- | --- |
| DOCX i ODT u samom Quill-u | **Danas** | Quill-ova polovina 766 | svakodnevna pisma, seminarski, CV: Quill je dovoljan |
| RTF | **Da** (runda 119) | korak 1667, dodatak u `LIBS:filters/` | otvara se i čuva kao `.docx` |
| QL Quill, WordStar, ProWrite, Amiga tekst, YUSCII | **Da, čitanje** (runda 119) | korak 1668; iz Wordworth-a i Final Writer-a samo reči | nastavlja kao `.odt`, original ostaje |
| Stari binarni Word `.doc` | **Još ne** (nije u 1668, koji pokriva starije programe) | Quill danas kaže da ga još ne čita i šta da uradite | tražite od pošiljaoca `.docx` ili PDF |
| *Pretvori u…* preko LibreOffice-a u pozadini i Pandoc-a | **Plan** (1338: `CONVERT <fajl>` i `CONVERT TO HTML` su kodirani, deo sa LibreOffice-om nije) | 1338 | — |
| *Otvori u LibreOffice-u* za ono što Quill ne može da sačuva | **Plan** | 766, uz Linux kutiju | — |
| LibreOffice sa Neo licem (Neo stil, meniji, prozor za fajlove, srpski šabloni na oba pisma) | **Plan, 1.1** | 1090 | za tabele i prezentacije, kad stigne |
| Pun nativni Neo office nad LibreOfficeKit-om | **Plan, 1.1** | 1026 | — |

**Suština:** ono što napišete u Quill-u je ODT ili DOCX, pa se isti fajl otvara u LibreOffice-u i Word-u na bilo kom drugom računaru, danas i kasnije. Ništa ne mora da se pretvara kad LibreOffice stigne.

## 5. Šta Quill još ne radi (današnje granice)

| Granica | Kad nestaje | Preporuka za krajnjeg korisnika |
| --- | --- | --- |
| veličina dokumenta | **Danas** (runda 112): do 4 MB teksta u prozoru | — |
| slajdovi sa beleškama na drugom ekranu | Neo još nema drugi ekran | beleške stoje u traci na istom ekranu (N) |
| podebljano i kurziv | **Danas** (runda 120), 1686 prava slova fonta | Programi › *Fontovi* pokazuju koji font ima koji rez; gde ga nema, Pero samo podeblja ili nagne obična |
| Neo još sam ne šalje posao štampaču | **Plan**, 708 do 711 (HP LaserJet) | izvezite u PDF i štampajte sa telefona ili drugog računara, ili kopirajte `.pcl` |
| komentari, kolone, praćene izmene | **Plan, 1.1**, 1612 i 1613 | sačuvajte `.orig.docx` koji je Quill napravio i njega vratite |
| prave fusnote u DOCX/ODT (danas: tekst na kraju sa podignutim brojem) | **Plan** | dovoljno za seminarski; za diplomski proverite sa profesorom |
| slike prevučene iz Ormara | **Plan** | koristite dugme za sliku |
| prozor čeka kao dijalog (Neo DOS nastavlja kad se zatvori) | **Plan** (Neo Kit prozor, 617 do 619) | — |

## 6. Šta sledi za Quill (Plan, usvojeno)

| Blok | Koraci | Šta ćete dobiti | Verzija |
| --- | --- | --- | --- |
| Tradicija tekst procesora | 1660 do 1668 | veliki dokumenti, *Prikaži kodove* (Alt+F3), F9 komandna linija i setovi tastera (Neo, Word, WordPerfect), brza ispravka, fraze i sinonimi, režim pisanja (F11), makroi kao Neo BASIC, formati kao LIBS: filteri | 1.0 |
| Moderan izgled i fontovi | 1675 do 1690 | **Danas** (runde 120 do 124): kartice i bočni panel, strana kao papir, pregled pre izbora, *Reci Peru* (Alt+Q), glatki fontovi, lep slog, grafikoni, slajdovi | 1.0 |
| Veći office | 1612, 1613, 1669 do 1673, 1691 | praćene izmene, komentari, kolone, cirkularna pisma, žive tabele, gramatika, formule, citati, PPTX/ODP | 1.1 |
| Pisanje udvoje | 1674 | dvoje ljudi u istom dokumentu na lokalnoj mreži | 1.2 |

Redosled i veličine: [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), odeljak *Quill kao mali Word*, i [QUILL-WORD.sr.md](QUILL-WORD.sr.md); koraci 1660 do 1691 opisani su u pregledu Quill tradicije (docs/QUILL-TRADITION.sr.md, PR #414).
