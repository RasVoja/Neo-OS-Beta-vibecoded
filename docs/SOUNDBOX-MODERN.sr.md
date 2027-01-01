# Hi Fi Sound Box sa modernim licem, i isto za svaki native program (nacrt, predloženi koraci 1739 do 1760)

*English: [SOUNDBOX-MODERN.md](SOUNDBOX-MODERN.md). Stanje: **usvojeno 31. decembra 2026** (vlasnik: *„Usvoji sve, kako je predloženo”*), upisano u ROADMAP-1.0 (koraci, prioritet uz Perove 1675 do 1690, princip u uvodu) i CONTRIBUTING pravilo 12. **Kodirano 1. januara 2027 (runda 125): 1739 do 1752**; šta je ostalo od 1739, 1745, 1747, 1748 i 1751 piše u ROADMAP-1.0. Odeljak 1 ispod opisuje program pre toga. Brojevi 1739 do 1760 bili su slobodni u main-u i u otvorenim PR-ovima (#415 do #420 drže 1700 do 1738) 31. decembra 2026; proveriti ponovo pre upisa.*

Vlasnik (31. decembar 2026): *„Generalno sam zadovoljan idejama, planiranim funkcijama naših native aplikacija. Quill smo lepo modernizovali, voleo bih da na sličan način modernizujem i GUI i funkcije svih naših native aplikacija. Za primer uzimam sada music box aka Gramofon kao multipraktik sound editor. Izgleda kao 8/16 bitna aplikacija po GUI-ju, iako ima dobre mogućnosti."*

**Kratak odgovor.** Funkcije su dobre i uglavnom planirane (Talas, Produkcija, Sonic Catcher, radio, vizuelizacije, zvučni fontovi, koraci 867, 885 do 893, 1530 do 1551). Ono što izgleda 8/16-bitno je **ljuska oko njih**: mali prozori stalne veličine, uvećan bitmap font sa kockicama, poseban prozor za svaki režim, a editor (Talas) uopšte nema prozor. Predlog je jedan moderan **prozor Sound Box-a sa sobama**, gladak i promenljive veličine, sa navikama koje ljudi znaju iz Audacity-ja 4, Ardour-a 9 i LMMS-a, a zatim ista **ljuska za svaki native program** (Quill-ovi koraci 1675 do 1682 postaju njen prvi korisnik). Retro lice ostaje kao prekidač, a ne kao jedini izbor.

## 1. Zašto danas izgleda 8/16-bitno (provereno u kodu na main-u, 31. decembar 2026)

| Šta | Gde u kodu | Šta oko vidi |
| --- | --- | --- |
| Svaki prozor je stalnih **640 × 400** | `const W: i32 = 640; const H: i32 = 400;` u `gramwin.rs`, `production.rs`, `catcher.rs` | mala kutija na sredini ekrana 1920 × 1080, bez menjanja veličine i bez maksimizovanja |
| Tekst je **bitmap font 8 × 16**, uvećan 2× ili 3× za displej | `c.text(x, y, …, 3, boja)` u `hifi_front` | kockaste cifre i naslovi, kao kućni računar iz osamdesetih |
| Sve je nacrtano od **ravnih pravougaonika** na stalnim pikselima | `c.rect(10, 26, 282, 262, …)` i slično | bez zaobljenih uglova, senki i dubine; ne prati SCALE |
| **Jedan prozor po režimu**: Disk i radio (`GRAMOPHONE`), Produkcija (`PRODUCTION`), Sonic Catcher (`CATCH`), editor zvučnog fonta | četiri odvojena programa na Traci | izgleda kao četiri mala alata, a ne jedan program za zvuk |
| **Talas (editor) nema prozor** | `talas.rs`: samo Neo DOS (`TALAS VIEW`, `CUT`, `FADE`…) | najjači deo, editor, nevidljiv je korisniku miša |
| Talas drži **16 bita mono na 24 kHz, najviše 20 sekundi** | `talas.rs` (bafer od 20 s) | još nije pravi editor za pesmu ili podkast |
| Plejer prikazuje **jednu fasciklu, 40 pesama** | `gramwin.rs` `MAX` | nema biblioteke, omota ni pretrage (planirano u 1533, 1534) |
| Glavni ulaz su tasteri od jednog slova | O fascikla, V vizuelizacija, R radio, Q kvalitet, N/P/S | brzo za nas, skriveno za sve ostale |

Šta je već dobro i ostaje: podešavanja kao običan tekst (`ENVARC:gramplace`, `gramskin`), Neo DOS komande za sve, markeri u WAV-ovom `cue ` delu, živi pregled `TALAS TRY` i `BYPASS`, stereo na brzini samog fajla (1530), FLAC, Ogg i Opus (1531), radio iz otvorenog imenika, izgled po temi.

## 2. Šta rade moderni FLOSS programi za zvuk (stanje 31. decembra 2026)

| Program (licenca, godina) | Šta njegov prozor radi, a ljudi to danas očekuju | Šta uzimamo | Šta ne uzimamo |
| --- | --- | --- | --- |
| **Audacity 4.0** (GPL, septembar 2026, novi Qt 6 interfejs) | obojeni klipovi sa jasnom glavom za reprodukciju, klipovi koji se preklapaju i pomeraju, **radni prostori** (gotov raspored za posao), trake alata koje sam slažeš, čistija početna kartica | radne prostore, obojene klipove, jasnu glavu, početni ekran; Audacity ostaje motor iza Talasa (1339) | ceo njegov model više traka u Talasu (to je posao Produkcije, M10 *Šta preskačemo*) |
| **Tenacity** (GPL, fork Audacity-ja 3, proveriti) | klasičan Audacity raspored, teme, bez telemetrije | dokaz da se miran klasičan raspored još traži: naš radni prostor *Klasičan* | — |
| **Ardour 9** (GPL, 9.0 sa GUI-jem za više dodira, 9.11 krajem 2026) | sve menja veličinu, kanali miksete, regioni, lenjir markera, **više dodira** u editoru i mikseti, stranica za petlje | dodir i uvećanje prstima, lenjir markera, kanale miksete za Produkciju, trake snimaka za Sonic Catcher | njegovu dubinu kao podrazumevanu (ostaje u 889 za napredne) |
| **LMMS 1.3** (GPL, 1.3.0-alpha.2 u septembru 2026) | editor pesme, editor ritma i basa, piano roll, bočni pregled zvukova i preseta | **bočni pregled** semplova, preseta i projekata za Produkciju | plutajuće pod-prozore u jednom prozoru (na malom ekranu prave nered) |
| **Zrythm** (AGPL, proveriti) | moderan jedan prozor, inspektor sa strane, vremenska linija i panel dole | **inspektor** (svojstva izabranog) sa strane | — |
| **Kwave** (GPL, KDE) i **ocenaudio** (zatvoren, samo kao uzor lakoće) | editor jednog fajla koji se odmah otvara, efekti sa pregledom uživo | brz početak i pregled dok se dugme okreće | — |

Izvori: izveštaji o izlasku Audacity-ja 4.0 (Phoronix, OMG! Ubuntu, MusicRadar, Sonicstate, septembar 2026); beleške o izdanjima Ardour 9.0 i 9.11 (ardour.org); beleška o LMMS 1.3.0-alpha.2 (AlternativeTo, septembar 2026). Stanje Tenacity-ja i Zrythm-a označeno je *proveriti*.

## 3. Predloženi koraci za Hi Fi Sound Box (1739 do 1752)

Svaki korak prati stalna pravila: mesto u padajućem meniju (u svojoj grupi) i u start meniju, ista funkcija u Neo DOS-u i Neo BASIC-u, pločica u Prefs-u i u *Više opcija…*, lako na vrhu i snaga ispod, izgled teme OS-a, bez novog programa (sve u Hi Fi Sound Box-u).

### 3a. Moderno lice (GUI)

| Korak | Krajnji korisnik (na vrhu) | Prilagođavanje (ispod) | DOS / BASIC | Srpski ugao | Inspirisano (izvor, platforma, godina) | Verzija | Obim |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1739 | **Jedan prozor, pet soba**: Hi Fi Sound Box otvara jedan prozor sa uskom trakom soba: *Slušaj* (biblioteka, disk, radio), *Uredi* (Talas), *Pravi* (Produkcija), *Snimaj* (Sonic Catcher), *Zvuci* (zvučni fontovi); `CATCH`, `PRODUCTION`, `TALAS` otvaraju isti prozor u svojoj sobi | koje sobe se vide, njihov redosled, traka levo ili gore; svaka soba može da se otcepi u svoj prozor | `SOUNDBOX ROOM EDIT\|LISTEN\|MAKE\|RECORD\|SOUNDS` | imena soba latinicom i ćirilicom (*Slušaj, Uredi, Pravi, Snimaj, Zvuci*) | Ardour-ove stranice Editor/Mixer/Cue (2020-e); početna kartica Audacity-ja 4 (2026); Amiga ekrani kao sobe (1985) | 1.0 | 2 č-m |
| 1740 | **Bilo koja veličina, glatko i oštro**: prozor menja veličinu i maksimizuje se, prati SCALE i EASIER, tekst je gladak sistemski font (1683), dugmad i ikone su vektorske iz seta ikona teme; veliki žuti displej postaje čist, oštar displej | najmanja veličina, gustina *Udobno / Zbijeno*; bitmap displej ostaje u retro licu (1752) | `SOUNDBOX SIZE 1280 800`, `SOUNDBOX DENSITY COMPACT` | ćirilica i latinica podjednako glatko na displeju (imena pesama sa starih YU ploča) | skalabilni programi KDE Plasme i GNOME-a (FLOSS); MorphOS (2000-e) | 1.0 | 2 č-m |
| 1741 | **Kontrole dole, uvek iste**: jedna traka ispod svake sobe sa puštanjem, pauzom, stop, nazad, napred, vremenom, glasnoćom i jačinom; upravlja onim što svira u kojoj god sobi da si; mini plejer na Traci i multimedijalni tasteri koriste isto | koja dugmad, velika ili mala, vreme u minutima ili taktovima | `SOUNDBOX PLAY\|PAUSE\|STOP` | — | Winamp (1997), Audacity traka za reprodukciju (2000), prednja ploča hi-fi linije | 1.0 | 1 č-m |
| 1742 | **Soba Slušaj kao moderan plejer**: biblioteka kao mreža omota ili spisak, pretraga dok kucaš, po izvođaču, albumu, fascikli, žanru; *Sada svira* sa velikim omotom, red sa strane; disk i Hi-Fi ploča postaju dva lica *Sada svira* | kolone, redosled, lice (*Omot*, *Hi-Fi*, *Disk*, *Gramofon* za Korenje); oslanja se na biblioteku 1534 i tagove 1533 | `SOUNDBOX FIND "<reči>"` | pretraga ne mari za š/s, č/c, ć/c, đ/dj i ćirilicu/latinicu (*Đorđe Balašević* = *Djordje Balasevic* = *Ђорђе Балашевић*) | Rhythmbox (FLOSS, 2001), Strawberry (FLOSS, 2018), foobar2000 (2002) | 1.0 | 2 č-m |
| 1743 | **Soba Uredi: talas koji možeš da dodirneš** (Talasov prozor, prozorski deo 867): talas celog fajla gore, uvećani deo ispod, izbor mišem, iseci, kopiraj, nalepi, obriši, utišavanja kao ručke na talasu, markeri i regioni na lenjiru; spektrogram na jedan klik | boje prate temu; talas, spektrogram ili oba; Neo DOS komande `TALAS` i dalje rade na otvorenom zvuku | `TALAS VIEW` otvara sobu | *Iseci kasetu na pesme* je dugme na početnom ekranu (1747) | obojeni klipovi i glava Audacity-ja 4 (2026); Sound Forge (1993); AudioMaster (Amiga, 1987) | 1.0 | 3 č-m |
| 1744 | **Efekti sa strane, čuješ pre nego što izabereš**: panel *Efekti* deli efekte po poslu (*Očisti*, *Glasnoća*, *Oblik*, *Prostor*, *Zabava*); klik otvara dugmad i odmah čuješ promenu na petlji izbora (TRY/BYPASS postaju vidljivi); *Primeni* ili dodaj u lanac | lanci kao preseti, deljeni sa grupnom obradom; inspektor izabranog regiona (dužina, brzina, glasnoća) | `TALAS TRY`, `TALAS CHAIN SAVE <ime>` | preseti *RTS / Radio Beograd* (EBU R128, proveriti), *Narodna u kafani* (EQ), *Kaseta 1985* (filter šuma trake) | živi pregled Sound Forge-a (1993); Zrythm inspektor; pregled u ocenaudio-u (uzor) | 1.0 | 2 č-m |
| 1745 | **Radni prostori po poslu**: jedan izbor gore: *Jednostavno* (pusti i iseci), *Podkast i glas*, *Pravljenje muzike*, *Snimanje*, *Klasično* (kao Tenacity); svaki pokazuje samo panele za taj posao | sopstveni radni prostor snimljen iz trenutnog rasporeda; *Jednostavno* je podrazumevano za nove korisnike i dečji profil | `SOUNDBOX WORKSPACE PODCAST` | radni prostor *Školski radio* za nastavnike (uz 743 do 747) | radni prostori Audacity-ja 4 (2026); rasporedi prozora u Ardour-u | 1.0 | 1,5 č-m |
| 1746 | **Reci Sound Box-u šta da radi i vidljiva istorija**: Alt+Q otvara polje: *normalizuj*, *ukloni šum*, *spoji*, srpski ili engleski, i komanda se otvara; panel *Istorija* nabraja svaku promenu, klik vraća na bilo koju | reči iz LUX akcija i običnih reči (982); dužina istorije | `SOUNDBOX DO "<reči>"`, `TALAS HISTORY` | razume srpske reči na oba pisma | Quill 1682; Word *Tell me* (2016); Photoshop History panel (1998) | 1.0 | 1 č-m |
| 1747 | **Početni ekran sa receptima**: Sound Box se otvara na *Skorašnje* (sa malim talasom svakog fajla) i recepte: *Očisti glasovnu poruku*, *Iseci kasetu ili ploču na pesme*, *Napravi melodiju zvona*, *Snimi podkast*, *Napravi ritam*; svaki recept otvara pravu sobu i radni prostor | početni ekran uklj/isklj; sopstveni recepti (recept je Neo BASIC makro) | `SOUNDBOX START ON\|OFF` | *Digitalizuj porodičnu kasetu* (porodične kasete iz jugoslovenskih godina), *Zvono od narodne* | LibreOffice Start Center (2011); GarageBand šabloni (2004) | 1.0 | 1 č-m |
| 1748 | **Prevuci i dodirni**: prevuci pesmu iz Fioke, sa stola ili iz sobe Slušaj u Uredi ili Pravi; prevuci region na sto kao nov fajl; uvećaj talas prstima, skroluj sa dva prsta, na ekranima na dodir i tačpedovima | mapa pokreta (1413); mesta za spuštanje istaknuta | — | — | više dodira u Ardour-u 9 (2026); prevlačenje na Workbench (Amiga, 1985) | 1.0 | 1 č-m |

### 3b. Funkcije, korak dalje

| Korak | Krajnji korisnik (na vrhu) | Prilagođavanje (ispod) | DOS / BASIC | Srpski ugao | Inspirisano (izvor, platforma, godina) | Verzija | Obim |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1749 | **Talas bez 20 sekundi**: otvori celu pesmu, predavanje ili kasetu od dva sata, u stereu na brzini samog fajla (kao 1530 za puštanje); izmene se čuvaju kao spisak i ništa se ne piše do *Snimi*, pa poništavanje nema granicu i trenutno je | spisak izmena je običan tekst pored fajla (`.talas`), čitljiv i za skripte; nativni put ostaje kad Audacity motor (1339) dođe u 1.1 | `TALAS OPEN <fajl>` isto | dugi snimci govora, predavanja, porodične kasete | Audacity-jevi nedestruktivni klipovi; ProTools spiskovi izmena (1990-e) | 1.0 | 3 č-m |
| 1750 | **Glas i muzička podloga** u radnom prostoru Podkast: dve trake u Uredi, glas i muzička podloga ispod; muzika se sama utiša kad glas govori (ducking); izvoz sa podkast glasnoćom | koliko i koliko brzo se utišava; i dalje jedan fajl na izlazu, pa Talas ostaje editor, a Produkcija više traka | `TALAS BED <muzika.wav> DUCK 12` | džinglovi za lokalni i školski radio | Audacity Auto Duck (2000-e); Hindenburg (uzor, 2010-e) | 1.0 | 1,5 č-m |
| 1751 | **Sonic Catcher i Produkcija sa modernim navikama**: Catcher pokazuje snimke kao trake, upis preko greške (punch in), deljenje na tišini, slušanje ulaza; Produkcija dobija bočni pregled semplova, preseta i projekata, kanale miksete sa merilima i više od četiri trake (do 16) | trake uklj/isklj; broj traka; fascikle pregleda (`SAMPLES:`, `DH0:Music/`) | `CATCH PUNCH <od> <do>`, `PRODUCTION TRACKS 16` | fascikla semplova *Srpski zvuci* (CC0 glasovi i povici koje sami snimamo, iz 872) | LMMS bočni pregled (2004, 1.3 u 2026); Ardour trake snimaka i kanali miksete | 1.0 | 2,5 č-m |
| 1752 | **Retro lice kao prekidač**: *Izgled programa: Moderno / Retro*; Retro vraća današnju Hi-Fi ploču, disk, gramofon za Korenje, bitmap displej i tastere od jednog slova, u istom prozoru promenljive veličine; svaka tema bira svoje podrazumevano (Amiga i klasične teme: Retro; Neo i moderne teme: Moderno) | podrazumevano po temi u fajlu teme (deo `soundbox`, Theme SDK); tasteri od jednog slova rade u oba lica | `SOUNDBOX FACE MODERN\|RETRO` | Gorenje hi-fi linija i RTB gramofon kao Retro lica (crtamo sami, bez znakova brenda) | Winamp klasični i moderni skinovi (2003); WMP skinovi | 1.0 | 1 č-m |

**Krajnji korisnik**: jedan program koji lako nađeš, početni ekran koji kaže šta može, talas koji možeš da dodirneš, efekti koje čuješ pre izbora, radni prostor *Jednostavno* sa samo onim što treba. **Prilagođavanje**: sobe, radni prostori, paneli, gustina, lice, dugmad kontrola, sopstveni recepti; sve u Prefs › Zvuk › *Hi Fi Sound Box* i u *Više opcija…*. **Srpski ugao**: pretraga koja ne mari za š/č/ć/đ i pismo, recepti za porodične kasete i zvona od narodnih pesama, preseti glasnoće za srpski radio, imena soba na oba pisma.

## 4. Princip za svaki native program: „Moderno lice, retro duša" (*Modern face, retro soul*)

Quill (1675 do 1682) i Sound Box (1739 do 1752) su dva odgovora na isto pitanje. Zapisan jednom, princip postaje pravilo za svaki native program (34 u [PROGRAMS.sr.md](PROGRAMS.sr.md)), a zajednički delovi idu u `neo-ui.library`, da ih svaki program ne crta ponovo.

| # | Pravilo | Šta znači u prozoru | Quill | Sound Box |
| --- | --- | --- | --- | --- |
| P1 | **Jedan program, sobe unutra** | režimi su sobe (kartice ili traka) jednog prozora, a ne posebni programi na Traci | — (jedna soba) | 1739 |
| P2 | **Bilo koja veličina, glatko, oštro** | menja veličinu, maksimizuje se, SCALE i EASIER, gladak sistemski font, vektorske ikone iz seta teme; nema stalnih 640 × 400 | 1678, 1683 | 1740 |
| P3 | **Početni ekran sa receptima** | *Skorašnje* sa slikom, *Novo* iz šablona ili recepta, jedan taster do praznog početka | 1680 | 1747 |
| P4 | **Komande po poslu** | kartice ili bočni panel grupišu komande po onome što radiš; padajući meni (u grupama, 1375) i meni desnog klika (1412) ostaju | 1675, 1676 | 1744 |
| P5 | **Vidi pre nego što izabereš** | živi pregled stilova, efekata, filtera; *Primeni* ili *Otkaži* | 1681 | 1744 |
| P6 | **Istorija koju vidiš** | panel *Istorija*; poništavanje bez male granice; *poništi umesto „Da li ste sigurni?"* (1417) | Win+U, 1417 | 1746, 1749 |
| P7 | **Reci mu šta da radi** | polje Alt+Q, srpski i engleski, oba pisma | 1682 | 1746 |
| P8 | **Radni prostori: lako na vrhu, snaga ispod** | *Jednostavno* kao podrazumevano (i za dečji profil), radni prostori po poslu, sopstveni snimljeni | Jednostavno 1118 | 1745 |
| P9 | **Prevuci, dodirni, Isečci** | prevlačenje između soba, programa i stola; uvećanje prstima i skrol sa dva prsta; sistemska polica Isečaka | 1677 | 1748 |
| P10 | **Prati temu; retro lice kao prekidač** | boje, okvir, ikone, fontovi i zvučni font teme OS-a (pravilo od 26. decembra 2026); staro lice programa ostaje kao *Retro* | 1684 | 1752 |
| P11 | **Isto u Neo DOS-u i Neo BASIC-u** | svako dugme ima svoju komandu; današnji tasteri i dalje rade | `QUILL …` | `SOUNDBOX …`, `TALAS …` |
| P12 | **Brzo i pristupačno** | otvara se za manje od sekunde, odgovara za 100 ms (1415), sve sa tastature, visok kontrast i krupan tekst (1500 do 1510) | 1660 | 1749 |

### Zajednički koraci za princip (predlog)

| Korak | Krajnji korisnik (na vrhu) | Prilagođavanje (ispod) | DOS / BASIC | Srpski ugao | Inspirisano | Verzija | Obim |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1753 | **Neo ljuska programa** u `neo-ui.library`: jedan gotov okvir koji koristi svaki native program: traka soba, zaglavlje sa pretragom i Alt+Q, bočni panel (inspektor), kontrole ili statusna traka dole, početni ekran, panel Istorija, radni prostori, menjanje veličine i SCALE | program navodi svoje sobe, panele i recepte u malom tekstualnom fajlu; tema ih crta | `LIBSTAT neo-ui` pokazuje verziju | sobe, recepti i Alt+Q reči na SR (oba pisma) i EN od prvog dana | MUI (Amiga, 1993); GNOME HIG i libadwaita (FLOSS, 2021); KDE Kirigami (FLOSS, 2016) | 1.0 | 3 č-m |
| 1754 | **Moderna provera**: spisak P1 do P12 u CONTRIBUTING i CI provera da je svaki native prozor promenljive veličine, da koristi ljusku i da ima komande u Neo DOS-u; program koji ne prođe vidi se u tabeli, a ne kao pokvaren build | tabela u docs/STATUS; izuzeci zapisani sa razlogom (sam Neo DOS, igre) | `TESTER MODERN` | — | Quill i Sound Box kao prva dva | 1.0 | 0,5 č-m |
| 1755 | **Quill prelazi na ljusku**: Quill-ove kartice, bočni panel, početni ekran i Alt+Q (1675 do 1682) grade se na 1753 umesto zasebno, pa ih sledeći programi koriste ponovo | ništa novo | — | — | — | 1.0 | 0 č-m (unutar 1675 do 1682, manje posla, ne više) |
| 1756 | **NeoPhoto i NeoFilm sa modernim licem**: sobe (*Biblioteka*, *Uredi*, *Izvoz*), početni ekran sa receptima (*Ispravi sken*, *Stara bakina fotografija*, *Film sa puta*), efekti sa pregledom, Istorija | prati 1753 | `NEOPHOTO ROOM`, `NEOFILM ROOM` | recept *Obnovi staru porodičnu fotografiju* | Darktable, digiKam, Shotcut (FLOSS) | 1.0 | 3 č-m |
| 1757 | **Tabela (Sheet), Fioka i Prefs sa modernim licem**: Tabela dobija kartice po poslu i bočni panel; Fioka bočni panel mesta i inspektor; Prefs početni ekran najkorišćenijih pločica | prati 1753 | — | — | LibreOffice Calc Notebookbar; bočne trake Nautilus-a i Dolphin-a (FLOSS) | 1.0 | 2,5 č-m |
| 1758 | **DreamCatcher, Neo BASIC, Putnik (Voyager) i Danas sa modernim licem** | prati 1753 | — | — | — | 1.1 | 3 č-m |
| 1759 | **Mali programi** (Kalkulator, Sat, Domar, Zaključan ekran, Snaps, Birač boja, editor ikona, Testerski sto): samo P2, P10, P11 i P12 (to su pločice i mali prozori; sobe bi bile previše) | prati 1753 | — | — | — | 1.1 | 1,5 č-m |
| 1760 | **Lekcije i pomoć za novo lice**: F1 pomoć svakog programa, kartica lekcije i priručnik prvo pokazuju moderno lice i kažu *Retro lice: jedan prekidač* | — | `LEARN SOUNDBOX` | SR i EN zajedno, snimci ekrana na odgovarajućem jeziku | — | 1.0 | 1 č-m |

**Krajnji korisnik**: svaki Neo program izgleda i ponaša se kao jedna porodica; ono što si naučio u Quill-u radi i u Sound Box-u, NeoPhoto-u i Tabeli. **Prilagođavanje**: ljuska ima iste prekidače svuda (sobe, paneli, gustina, lice, radni prostori). **Srpski ugao**: ljuska govori srpski na oba pisma kao ravnopravan jezik (Alt+Q, pretraga bez dijakritika, recepti za srpske domove i škole), što nijedan veliki kancelarijski ili zvučni program ne radi.

## 5. Obim (procena)

| Deo | Koraci | Verzija | Obim |
| --- | --- | --- | --- |
| Sound Box, moderno lice | 1739 do 1748 | 1.0 | 16,5 č-m |
| Sound Box, funkcije | 1749 do 1752 | 1.0 | 8 č-m |
| Ljuska i provera | 1753 do 1755 | 1.0 | 3,5 č-m |
| Ostali programi | 1756, 1757, 1760 | 1.0 | 6,5 č-m |
| Ostali programi | 1758, 1759 | 1.1 | 4,5 č-m |
| **Ukupno** | 22 koraka | | **1.0: 34,5 č-m, 1.1: 4,5 č-m, ukupno 39 č-m** |

Predloženi redosled: 1753 (ljuska) zajedno sa 1683 (glatka slova), da Quill-ovi 1675 do 1682 i Sound Box od početka dele ljusku; zatim 1739, 1740, 1741, 1743, 1749 (editor dobija prozor i gubi 20 sekundi); zatim 1742 i 1744 do 1748; 1750 do 1752; zatim 1756, 1757, 1760; 1758 i 1759 u 1.1. Ako se usvoji, tabela veličina u ROADMAP-u (SR i EN) i spiskovi planiranih updatea dobijaju redove.

## 6. Pitanja za vlasnika

| Pitanje | Predlog |
| --- | --- |
| Usvojiti 14 koraka za Sound Box (1739 do 1752)? | Da, kao gore |
| Usvojiti princip *Moderno lice, retro duša* (P1 do P12) kao pravilo za sve native programe? | Da, upisan u uvod ROADMAP-1.0 i CONTRIBUTING, pored opšteg GUI principa |
| Zajednički koraci 1753 do 1760? | Da; 1753 prvi, da se Quill i Sound Box grade na njemu |
| Podrazumevano lice | *Moderno* u Neo i modernim temama, *Retro* u Amiga, klasičnim Mac i retro temama, jedan prekidač |
| Imena soba | SR: *Slušaj, Uredi, Pravi, Snimaj, Zvuci*; EN: *Listen, Edit, Make, Record, Sounds* |
| Gde u redosledu kodiranja | zajedno sa Quill-ovim 1675 do 1690, jer dele ljusku i fontove |
