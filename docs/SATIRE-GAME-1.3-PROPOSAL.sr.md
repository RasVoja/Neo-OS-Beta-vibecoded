# Igra po Domanoviću, Nušiću i Rajsu za 1.3: predlog

[English](SATIRE-GAME-1.3-PROPOSAL.md) · **Srpski** · Predlog, 30. decembar 2026, dopunjen istog dana (Zaludija, avantura, okvir *Neka čudna zemlja*, omaži) · **Usvojeno 30. decembra 2026: opcija F (obe igre), koraci 1453 do 1464, tema 9 u [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md)**. Tekst ispod je predlog kako je bio; brojevi P1-P7 i E1-E8 su postali koraci 1453-1464.

Vlasnik je napisao (30. decembar 2026): *„Za 1.3 i dalje: predlog igre. Razradi koristeći pripovetke Domanovića i Nušića kao i Čujte Srbi A. Rajsa.”* Ova strana je **predlog**: ne menja [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md) i nijedan korak još nema broj. Brojevi dolaze tek kad vlasnik izabere opciju, od prvog slobodnog broja na main-u i u otvorenim PR-ovima. Svaki broj rada je **procena** (1 č-m = 160 sati).

Važe ista pravila kao u [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md): slike i zvuk samo iz CC0 i slobodnih licenci, prerađeni u Neo izgled; SR (ćirilica i latinica) i EN od prvog builda; *Win* u tekstu; nijedna prečica ni podrazumevani taster na Z ili Y; ikona u Arkadi i stavka u Neo meni › Igre › Neo igre; igra iz Neo DOS-a, prozora i Neo BASIC-a; igra u mreži gde odgovara (1373).

## 1. Ideja u jednoj rečenici

Ti si novi pisar u načelstvu jedne izmišljene palanke u izmišljenoj zemlji. Svako jutro stižu molbe, preporuke i naredbe odozgo; svaka odluka pomaže tebi danas ili palanci sutra, retko oboma. Smeh dolazi iz pravila koja nagrađuju porok odmah, a naplaćuju ga kasnije.

## 2. Šta već postoji (ne dupliramo)

| Igra u planu 1.3 | Korak | Kako se ovaj predlog odnosi |
| --- | --- | --- |
| Školsko zvono (školska avantura) | 960 | Drugačiji žanr; ovde dodajemo samo vezu za lektiru (Neo škola), ne novu školsku igru |
| Dijana i izgubljeni gramofon (klikni i istraži) | 968 | Koristimo isti Neo BASIC komplet za priče i dijaloge, bez novog motora |
| Preferans i Remi (kafanske karte) | 966 | Kafana iz te igre postaje scena „Veče u kafani”; crteži se dele |
| Epski junaci (strategija, Marko Kraljević) | 1359-1374 | Domanovićev *Kraljević Marko po drugi put među Srbima* ide kao **gostovanje** Marka iz Epskih junaka, ne kao druga igra o Marku |
| Ja volim Srbiju (izgled, Čika Bre, `РЕЧНИК`) | 590-597 | Čika Bre gostuje u kafani; rečnik dobija reči iz igre (naše definicije) |
| `neo-game.library`, uređivač, odličja, mreža | 924-928, 1385-1386, 1370-1373 | Sve se koristi kako jeste |

Nijedna igra u 1.3 danas nije satira ni igra odluka o vlasti i birokratiji, pa ovo ne preklapa ništa.

## 3. Glavna petlja

| Faza | Šta igrač radi | Šta se meri |
| --- | --- | --- |
| **Jutro** | Stiže pošta: molbe građana, pisma s preporukom, naredbe iz prestonice | |
| **Dan** | Za svaki papir biraš: *po zakonu*, *po vezi*, *po narodu* ili *odloži* (fioka) | Četiri merača: **Narod**, **Kasa**, **Ugled kod vlasti**, **Savest** |
| **Veče u kafani** | Čuješ šta se priča: posledice tvojih odluka kao šaljive glasine; Čika Bre komentariše | Glasine otkrivaju skrivene posledice |
| **Kraj nedelje** | Preokret iz priče: stiže inspektor, menja se ministar, raspisani su izbori | Merači se slažu u kraj čina |
| **Kraj igre** | Pismo „Doktora iz Lozane” procenjuje tvoju palanku: vrline i mane koje si gajio | Jedan od više krajeva |

Veza dodaje Ugled odmah, a Savest i Narod padaju nedelju kasnije. Fioka ne košta ništa danas, ali papiri se gomilaju (Domanovićevo *Mrtvo more*: ništa se ne pomera). Dobar kraj se dobija samo poštenom igrom kroz više nedelja, ali nikad nije lak.

## 4. Kako satira postaje igra

Sve scene, dijalozi i likovi su **naši**, napisani u duhu dela. Iz dela uzimamo ideju i situaciju, ne tekst.

| Delo (godina) | Ideja iz dela, prepričana | Mehanika |
| --- | --- | --- |
| Domanović, *Stradija* (1902) | Zemlja u kojoj se ministri smenjuju brže nego što stignu da pročitaju svoje naredbe | Ministar se menja na nekoliko dana; nove naredbe poništavaju stare; čuvaš dosije da dokažeš šta je važilo |
| Domanović, *Vođa* (1901) | Narod bira vođu i ide za njim, ne pitajući kuda | Epilog na putu: mapa je skrivena, gomila tapše na svaki izbor; na kraju se otkriva ko je vodio |
| Domanović, *Ukidanje strasti* (1898) | Vlast ukazom ukida ljudske strasti | Apsurdan ukaz koji moraš da sprovedeš: obilazak kuća, beleženje „zabranjenih” osećanja |
| Domanović, *Danga* (1899) | Ljudi se otimaju da dobiju žig vlasti | Građani traže pečat koji ih ponižava; biraš između odobravanja vlasti i dostojanstva ljudi |
| Domanović, *Mrtvo more* (1902) | Društvo u kome se ništa ne pomera | Fioka i gomila papira; „mrtvo more” raste ako odlažeš |
| Domanović, *Razmišljanje jednog običnog srpskog vola* (1902) | Životinja misli jasnije od ljudi oko nje | Vo kao glas razuma na ekranima učitavanja i u savetima |
| Nušić, *Sumnjivo lice* (napisano 1887, igrano 1923) | Glasina o tajnom inspektoru izludi celo načelstvo | Čin 2: imaš tri dana da sakriješ greške pre nego što „sumnjivo lice” stigne; Dijana njuši ko je ko |
| Nušić, *Protekcija* (1889) | Posao se ne dobija znanjem nego pismom | Gomila pisama s preporukom za jedno radno mesto; kandidati imaju stvarne veštine koje vidiš samo ako pitaš |
| Nušić, *Narodni poslanik* (napisano 1883, igrano 1896) | Izbori u palanci, obećanja bez pokrića | Čin 3: kampanja; svako obećanje je kartica koju moraš kasnije da isplatiš |
| Nušić, *Gospođa ministarka* (1929) | Kad jedan član porodice dođe do vlasti, cela familija traži svoje | Rođaci kucaju na vrata posle svakog unapređenja |
| Nušić, *Pokojnik* (1937) | Čovek proglašen mrtvim vrati se, a drugi su već podelili njegovo | Zagonetka sa papirima: vratiti „pokojniku” ime i imovinu kroz šaltere |
| Rajs, *Čujte Srbi! Čuvajte se sebe* (napisano 1928) | Prijatelj spolja nabraja vrline naroda (hrabrost, gostoljubivost, srdačnost) i mane koje ga koče (partijska strast, veze, zavist, nepoštovanje tuđeg rada) | Merač **Savest** i „Sveska Doktora iz Lozane”: svaka odluka upisuje vrlinu ili manu; kraj je pismo u našim rečima |

## 5. Srpski ugao

| Šta | Kako |
| --- | --- |
| Lektira | Domanović i Nušić su školska lektira: režim *Neo škola* uz svaki čin daje kratko prepričavanje dela i pitanja za razgovor (veza sa 743-747) |
| Jezik | Ćirilica i latinica, stare reči (načelstvo, kmet, pisar, ukaz) sa objašnjenjem jednim klikom, iz Biblioteke znanja (748-749) i `РЕЧНИК`-a |
| Palanka | Izgled i zvuci srbijanske palanke oko 1900: kaldrma, pijaca, kafana, zvono crkve; naši crteži |
| Dijana | Basetka Dijana je pas načelstva: njuši glasine i sumnjiva lica (pomoć u činu 2). Dijanu crtamo mi |
| Čika Bre | Gost iz izgleda *Ja volim Srbiju*, komentator u kafani |
| Domaća odličja | Naša imena, na primer *Bez veze* (zaposlio nikoga preko veze), *Prazna fioka*, *Doktor bi bio zadovoljan* |

## 6. Opcije

| Opcija | Šta je | Izvori | Inspired by | Oko |
| --- | --- | --- | --- | --- |
| **A. Stradija** | Igra kartica odluka: prevuci levo ili desno; ministri se smenjuju, merači padaju | Domanović | Reigns (Nerial, 2016) | 3 č-m |
| **B. Načelstvo: Sumnjivo lice** | Sto sa papirima: pečati, fioka, pisma s preporukom, inspektor stiže | Nušić | Papers, Please (Lucas Pope, 2013) | 3,5 č-m |
| **C. Narodni poslanik** | Laka strategija izbora u palanci, obećanja kao kartice, mreža: dva kandidata preko LAN-a | Nušić + Rajs | Democracy (Positech Games, 2005), Tropico (PopTop Software, 2001) | 4 č-m |
| **D. Čuvajte se sebe** (preporuka) | Jedna igra u tri čina (A, B, C) + epilog *Vođa* + Sveska Doktora iz Lozane kroz celu igru; zajednički motor štedi oko 2 č-m | sva tri autora | sve gore + Suzerain (Torpor Games, 2020) | 8,5 č-m |

**Preporuka: D**, sa činom 1 (*Stradija*) kao prvim buildom, pa da se igra može probati rano. Ako je 1.3 tesna, A sama je najmanji pravi početak.

## 7. Predlog koraka za opciju D (bez brojeva)

| Korak | Šta | Oko |
| --- | --- | --- |
| P1 | Motor priče i kartica nad `neo-game.library` i Neo BASIC kompletom za priče iz 968; `IGRA RUN CUVAJTE` u Neo DOS-u, Neo BASIC naredbe `CARD`, `METER`, `CHOICE` | 1,5 č-m |
| P2 | Čin 1 *Stradija* (kartice, smena ministara, ukaz o strastima, danga) | 1,25 č-m |
| P3 | Čin 2 *Načelstvo* (sto, pečati, fioka, protekcija, inspektor, Dijana njuši) | 1,75 č-m |
| P4 | Čin 3 *Narodni poslanik* (kampanja, obećanja, rođaci posle pobede; LAN i hot-seat za dva kandidata) | 1,75 č-m |
| P5 | Epilog *Vođa*, Sveska Doktora iz Lozane i više krajeva | 0,75 č-m |
| P6 | Crteži palanke, kafana iz 966, CC0 zvuci, SR ćir/lat + EN tekst, strana *Zasluge* (927) | 0,75 č-m |
| P7 | Blagi i dečji režim, *Neo škola* lektira, *Napravi svoju Stradiju* (sopstvene kartice u Neo BASIC IDE-u), odličja | 0,75 č-m |
| | **Ukupno** | **8,5 č-m** |

Sa 8,5 č-m, verzija 1.3 bi išla sa oko 193,25 na oko 201,75 č-m.

**Za krajnjeg korisnika:** jedno dugme za sve odluke (režim sa jednim dugmetom iz 933), stalno automatsko snimanje, objašnjenje svake stare reči jednim klikom, sat koji može da se isključi. **Za prilagođavanje:** sopstveni špil kartica i sopstvena palanka u uređivaču (928), nivo humora (blago, oštro), izbor pisma ćirilica/latinica nezavisno od jezika sistema, veličina slova u papirima.

## 7a. Zaludija, čudna zemlja (dopuna, 30. decembar 2026)

Vlasnik je dopisao: *„Treba mi i kao čudna neka zemlja, kao ovaj razrađen predlog, ali i kao razrađenija originalna avantura.”* Zato obe igre (opcija D i avantura E) žive u **istoj izmišljenoj zemlji**, sa istim mestima, ustanovama i likovima. Zemlja je naša; ime *Zaludija* (EN *Futilia*) dolazi od reči *zalud*. Nije Srbija, nije nijedna stvarna država, ali svako će prepoznati ponešto.

### Mesta

| Mesto (EN) | Šta je | Odakle ideja |
| --- | --- | --- |
| **Donja Čekalica** (*Lower Waitsby*) | Palanka gde igra počinje: načelstvo, pošta, škola, pijaca, crkva i kafana *Kod tri ukaza* | palanka iz Nušićevih komedija |
| **Glavograd** (*Headburgh*) | Prestonica: ministarstva, *Hodnik bez kraja* sa šalterima od 1 do 99 i tajnim šalterom 0 | *Stradija* |
| **Žigovo** (*Brandwick*) | Grad u kome se ljudi ponose pečatom na čelu; ko nema pečat, ne postoji | *Danga* |
| **Mrtvo jezero** (*Stillwater*) | Mirna voda u kojoj tonu svi započeti poslovi; skela koja nikad ne isplovi | *Mrtvo more* |
| **Poštenjak** (*Plainfield*) | Selo vrednih ljudi koji rade, ugoste i ne traže ništa; vrline iz Rajsove knjige | *Čujte Srbi* |
| **Granični prelaz Tamoamo** (*Thereandback*) | Carinarnica gde stižu stranci, među njima i Doktor iz Lozane | Rajsov dolazak spolja |

### Ustanove i običaji

| Ustanova ili običaj | Kako radi u igri |
| --- | --- |
| **Ministarstvo za ministarstva** | Osniva nova ministarstva; svako ima svoj pečat i svoj obrazac |
| **Ministarstvo strasti** | Sprovodi ukaz o ukidanju strasti; inspektori beleže ko se smejao |
| **Zavod za preporuke** | Izdaje pisma s preporukom za pisma s preporukom |
| **Komisija za osnivanje komisije** | Sastaje se svakog dana; zapisnik je uvek isti |
| **Smena ministara utorkom** | Svakog utorka novi ministar; prvi ukaz uvek glasi: „Svi raniji ukazi važe dok ih se neko seća” |
| **Novac: obećanica** | Novčanica koja vredi koliko i obećanje na njoj; kad se obećanja ne isplate, cene rastu |
| **Veliki pečat Zaludije** | Bez njega nijedan papir ne važi; baš on nestaje u avanturi |

### Likovi (svi naši)

| Lik (EN) | Uloga |
| --- | --- |
| **Mladen Pisarević** (*Mladen Clerkson*), može drugo ime | Ti: novi pisar, pošten i zbunjen |
| **Načelnik Sreten Odložić** (*Chief Sreten Postpone*) | Šef koji sve odlaže za posle praznika; kandidat na izborima |
| **Gospođa Persa Odložić** | Ima rođaka za svako radno mesto |
| **Jova Glasina** (*Jova Rumour*) | Kafedžija; zna sve pre nego što se desi |
| **Učiteljica Milica Ravnić** | Jedina čita zakone do kraja; saveznica |
| **Kmet Radovan iz Poštenjaka** | Glas zdravog razuma sa sela |
| **Vo Belko** (*Whitey the Ox*) | Misli jasnije od svih; daje savete (sistem pomoći) |
| **Dijana**, basetka načelstva | Njuši tragove, glasine i sumnjiva lica; Dijanu crtamo mi |
| **Čika Bre** | Gost iz izgleda *Ja volim Srbiju*, komentator u kafani |
| **Doktor iz Lozane** | Izmišljeni stranac koji piše svesku o vrlinama i manama Zaludije |
| **Putnik sa koferom** | Svi misle da je tajni inspektor |
| **Marko** | Gost iz Epskih junaka, dojaše u Glavograd i ne razume ništa (po Domanoviću) |

## 7b. Avantura: *Zaludija: Pisar i pečat* (opcija E, razrađeno)

Klikni-i-istraži avantura na istom Neo BASIC kompletu za avanture kao korak 968, u Zaludiji. Igra traje oko 4 do 6 sati, sedam poglavlja, oko 30 scena.

**Priča.** Na dan kad se po palanci pronese glas da stiže tajni inspektor, iz načelstva nestaje **Veliki pečat Zaludije**. Bez pečata nijedan papir ne važi, a u utorak dolazi novi ministar koji će sve što nije opečaćeno proglasiti nevažećim. Ti, novi pisar, i Dijana imate do utorka da nađete pečat. Problem: da bi te primili na posao, treba ti papir sa pečatom.

### Okvir priče: *Neka čudna zemlja* (dopuna)

Vlasnik je predložio i *„Bila jednom jedna čudna zemlja”*. To je Domanovićev okvir iz *Stradije*: pripovedač putuje po svetu tražeći zemlju svojih predaka, za koju je slušao da je zemlja hrabrih i poštenih ljudi, a kad je najzad nađe, sve u njoj je naopako. Po *Stradiji* i *Dangi* snimljen je i TV film *Neka čudna zemlja* (Dragan Marinković, RTB, 1988).

| Šta uzimamo | Kako |
| --- | --- |
| Okvir iz *Stradije* (javni domen) | Avantura počinje **prologom**: stiže pismo od dede iz tuđine: „Vrati se u moju zemlju, tamo su ljudi hrabri i pošteni.” Ti putuješ, prelaziš granicu Tamoamo i stižeš u Zaludiju, gde se jezik poklapa, a ništa drugo ne |
| Kraj okvira | U kraju *Bez pečata* nađeš i dedinu zemlju: ljude iz Poštenjaka. Deda nije lagao, samo ih nisi tražio na pravom mestu |
| TV film iz 1988. | Samo u *Inspired by*. Ništa iz filma: ni scenario, ni kadar, ni muzika, ni izgled likova (prava ima autor i RTS kao naslednik RTB-a) |

Prolog je mala scena od oko 0,25 č-m, ulazi u korak E3 (E3 = 1,5 č-m, avantura E = 8,5 č-m, F = 15 č-m).

### Omaži britanskoj komediji: *Mućke*, *Leteći cirkus Montija Pajtona*, *'Alo 'Alo!*

Vlasnik je napisao: *„Nije loše imati reference na Mućke i Monti Pajtona, kako i koliko je dozvoljeno. Može i 'Alo 'Alo.”*

| Serija | Omaž u Zaludiji (sve naše reči i crteži) | Gde |
| --- | --- | --- |
| *Mućke* (Only Fools and Horses, BBC, 1981) | Pijačar sa trotočkašem koji prodaje obećanice „po fabričkoj ceni” i uvek kaže da će *sledeće godine sigurno*; kapa i kaput po našem crtežu, ne po glumcu | pijaca u Donjoj Čekalici, poglavlje 1 |
| *Leteći cirkus Montija Pajtona* (BBC, 1969) | U Ministarstvu strasti radi *Odeljenje za smešan hod* (prijavi hod, dobij dozvolu); inspektor upada kad ga niko ne očekuje; džinovsko stopalo kao prelaz između scena | Glavograd, poglavlja 3 i 4 |
| *'Alo 'Alo!* (BBC, 1982) | Jova Glasina u kafani krije Veliki pečat u kobasici, a poruke stižu od kurira koji kaže „reći ću ovo samo dvaput, za svaki slučaj” | kafana *Kod tri ukaza*, poglavlja 2 i 7 |

**Koliko je dozvoljeno (nije pravni savet, proveriti pre izdanja):**

| Smemo | Ne smemo |
| --- | --- |
| Situaciju i šalu u **našim** rečima, kao omaž ili parodiju (EU direktiva 2001/29, čl. 5(3)(k) dozvoljava parodiju) | Isečke, kadrove, zvuk, muziku (ni najavnu špicu), fotografije i likove glumaca |
| Naslove serija u zaslugama i *Inspired by*, sa godinom i BBC-jem | Imena likova (Del Boy, Rodni, René, gospođa Edit...) i doslovne rečenice iz scenarija |
| Jedan kratak citat sa izvorom, kao u već usvojenom jajetu *Milioneri* (1020), samo u OS-u | Ime *Monty Python* ni logo kao deo imena igre, menija ili promocije (to je zaštićen znak); samo u zaslugama |
| Prekidač *Šale* uključuje i isključuje omaže (isti prekidač kao 1020) | Da se igra predstavlja kao zvaničan proizvod ili da je BBC odobrio |

Omaži ne menjaju procenu: deo su scena u E3 i E4.

### Poglavlja

| # | Poglavlje (EN) | Mesto | Glavna zagonetka | Vrlina ili mana u igri |
| --- | --- | --- | --- | --- |
| 1 | **Papir bez pečata** (*A Paper Without a Stamp*) | Donja Čekalica | Začarani krug: posao traži pečat, pečat traži posao; rešenje kroz lanac usluga po palanci | protekcija ili poštenje |
| 2 | **Sumnjivo lice** (*The Suspicious Person*) | Donja Čekalica, kafana | Otkrij ko je pravi inspektor; Dijana njuši kofer, razgovori se ukrštaju; putnik je u stvari putujući prodavac kišobrana | glasine |
| 3 | **Hodnik bez kraja** (*The Endless Corridor*) | Glavograd | Lavirint šaltera: svaki obrazac traži drugi obrazac; nađi šalter 0 | strpljenje |
| 4 | **Ministarstvo strasti** (*The Ministry of Passions*) | Glavograd | Prokrijumčari smeh kroz ministarstvo u kome je smeh zabranjen; Marko kao gost pravi metež | sloboda |
| 5 | **Žigovo** (*Brandwick*) | Žigovo | Gradonačelnik zna gde je pečat, ali priča samo sa onima koji nose žig; biraš da li ćeš ga staviti | dostojanstvo |
| 6 | **Mrtvo jezero** (*Stillwater*) | Mrtvo jezero, Poštenjak | Pečat je potonuo sa jednim „projektom”; popravi skelu tako da se tri ministarstva slože; seljaci iz Poštenjaka pomažu bez pitanja | rad i sloga |
| 7 | **Vođa i izbori** (*The Leader and the Vote*) | Donja Čekalica | Načelnik Odložić tvrdi da je on našao pečat i ide na izbore; rasprava na trgu, gomila ide za maskiranim vođom; otkrivaš ko je pod maskom | istina |

### Kako se igra

| Deo | Šta |
| --- | --- |
| Glagoli | *Gledaj*, *Uzmi*, *Pričaj*, *Daj*, *Opečati* i *Dijana, njuši* |
| Razgovor | Svaki odgovor ima ton: *po zakonu*, *preko veze*, *za narod*; ton menja ko će ti dalje pomoći |
| Papiri | Inventar ima fasciklu: obrasci se kombinuju (molba + taksa + potpis = rešenje) |
| Sveska Doktora iz Lozane | Beleži vrline i mane koje si pokazao; menja kraj |
| Pomoć | Vo Belko daje savet u tri stepena (nagoveštaj, jasnije, rešenje) |
| Pravila dobre avanture | Nema smrti i nema slepe ulice: igra se uvek može završiti; snimanje bilo kad |

### Krajevi

| Kraj | Kada | Šta Doktor napiše |
| --- | --- | --- |
| **Pečat narodu** | pošteno kroz većinu poglavlja | da Zaludija ima nade |
| **Pečat vezi** | preko veza | šaljivo pismo o rođacima na svim položajima |
| **Pečat u fioci** | najviše odlaganja | da se u Zaludiji opet ništa nije promenilo |
| **Bez pečata** (skriven) | ako ubediš palanku da veruje jedni drugima i bez pečata | najlepše pismo u igri |

### Predlog koraka za avanturu E (bez brojeva)

| Korak | Šta | Oko |
| --- | --- | --- |
| E1 | Dopuna kompleta za avanture iz 968: fascikla papira, glagol *Opečati*, ton razgovora, Sveska, Neo DOS `IGRA RUN ZALUDIJA`, Neo BASIC `SCENE`, `TALK`, `FORM` | 1 č-m |
| E2 | Zaludija kao zajednički svet: mapa, mesta, likovi, rečnik zemlje (deli se sa opcijom D) | 0,75 č-m |
| E3 | Prolog (dedino pismo, granica Tamoamo), poglavlja 1 i 2 (Donja Čekalica) | 1,5 č-m |
| E4 | Poglavlja 3 i 4 (Glavograd) | 1,25 č-m |
| E5 | Poglavlja 5 i 6 (Žigovo, Mrtvo jezero, Poštenjak) | 1,25 č-m |
| E6 | Poglavlje 7, četiri kraja, pisma Doktora iz Lozane | 0,75 č-m |
| E7 | Crteži oko 30 scena (naši, uz CC0 delove), zvuk, SR ćir/lat + EN tekst, glas Neo za čitanje teksta kao opcija | 1,5 č-m |
| E8 | Pomoć Vola Belka, blagi i dečji režim, *Neo škola* lektira, test cele igre u CI-ju (`IGRA TEST`) | 0,5 č-m |
| | **Ukupno** | **8,5 č-m** |

**Mreža:** avantura je za jednog igrača; preko LAN-a ili interneta (1373) mogu se samo uporediti Sveske i krajevi sa prijateljem.

**Za krajnjeg korisnika:** jedno dugme za sve radnje, isticanje predmeta tasterom Space, stalno automatsko snimanje, pomoć u tri stepena. **Za prilagođavanje:** svoje ime i izgled pisara, nivo humora, pismo ćirilica/latinica, veličina slova, *Napravi svoje poglavlje* u Neo BASIC IDE-u.

### Opcije sa avanturom

| Opcija | Šta | Oko |
| --- | --- | --- |
| **E. Zaludija: Pisar i pečat** | Samo avantura | 8,5 č-m |
| **F. Zaludija, obe igre** (nova preporuka) | Opcija D (zemlja kao igra odluka u tri čina) i avantura E u istom svetu; deljeni svet, crteži i motor štede oko 2 č-m | 15 č-m |

**Nova preporuka: F**, jer je vlasnik tražio i čudnu zemlju i razrađenu avanturu. Prvo avantura poglavlja 1 i 2, jer postavljaju svet koji igra odluka posle koristi. Sa F, verzija 1.3 bi išla sa oko 193,25 na oko 208,25 č-m.

**Dodatni Inspired by za avanturu:** The Secret of Monkey Island (Lucasfilm Games, Amiga i PC, 1990), Day of the Tentacle (LucasArts, PC, 1993), Discworld (Perfect Entertainment, PC, 1995), The Hitchhiker's Guide to the Galaxy (Infocom, više platformi, 1984), Disco Elysium (ZA/UM, PC, 2019).

## 8. Prava i tekstovi

| Pitanje | Stanje | Šta radimo |
| --- | --- | --- |
| Originalni tekstovi | Domanović (umro 1908), Nušić (1938) i Rajs (1929) su u **javnom domenu** u Srbiji i EU (70 godina posle smrti autora, ZASP) | I pored toga **prepričavamo, ne citiramo**: sve scene i rečenice pišemo mi. Iz dela uzimamo samo naslove (u zaslugama i *Inspired by*) i ideje |
| Savremena izdanja i prevodi | Priređivački tekstovi, napomene, ilustracije i **engleski prevodi** mogu imati svoja prava | Ne koristimo ih. Engleska verzija igre je naš prevod našeg srpskog teksta |
| Filmovi, serije, predstave po delima | Imaju svoja prava (scenario, glumci, muzika, slike) | Ništa iz adaptacija: ni kadar, ni muzika, ni izgled likova |
| Imena likova iz drama | Slobodna, ali vezana za poznate adaptacije | Svi likovi su naši i imaju naša imena |
| Rajs kao stvarna osoba | Istorijska ličnost, poštovan u Srbiji | Ne pojavljuje se kao lik ni karikatura; u igri je izmišljeni „Doktor iz Lozane”, a Rajs i njegovo delo stoje u zaslugama |
| Osetljivost | Satira o vlasti i manama društva | Bez stvarnih živih političara, stranaka i današnjih događaja; bez podsmeha drugim narodima; zemlja i palanka su izmišljene |
| *Mućke*, *Monti Pajton*, *'Alo 'Alo!* | Vlasnik želi omaže (30. decembar 2026); *Milioneri* (1020) ostaje u OS-u | Samo omaži u našim rečima, vidi odeljak 7b, *Omaži britanskoj komediji* |
| Dijana | Logo, crtamo je mi | Ista Dijana kao u ostalim igrama; nijedan spoljni crtež |

## 9. Inspired by

| Izvor | Platforma | Godina |
| --- | --- | --- |
| Radoje Domanović, satirične pripovetke (*Ukidanje strasti*, *Danga*, *Vođa*, *Kraljević Marko po drugi put među Srbima*, *Stradija*, *Mrtvo more*, *Razmišljanje jednog običnog srpskog vola*) | štampa, Srbija | 1898-1902 |
| Branislav Nušić, komedije (*Narodni poslanik*, *Sumnjivo lice*, *Protekcija*, *Gospođa ministarka*, *Pokojnik*) | pozorište, Srbija | 1883-1937 |
| Arčibald Rajs, *Čujte Srbi! Čuvajte se sebe* | rukopis, objavljen posle autorove smrti | napisano 1928 |
| Reigns (Nerial) | iOS, Android, PC | 2016 |
| Papers, Please (Lucas Pope) | PC | 2013 |
| Democracy (Positech Games) | PC | 2005 |
| Tropico (PopTop Software) | PC | 2001 |
| Suzerain (Torpor Games) | PC | 2020 |
| The Oregon Trail (MECC), za epilog na putu | Apple II | 1985 |
| *Neka čudna zemlja* (Dragan Marinković, po Domanoviću), samo kao podsticaj za okvir | TV film, RTB | 1988 |
| *Mućke* (Only Fools and Horses, John Sullivan) | TV, BBC | 1981 |
| *Leteći cirkus Montija Pajtona* (Monty Python's Flying Circus) | TV, BBC | 1969 |
| *'Alo 'Alo!* (David Croft, Jeremy Lloyd) | TV, BBC | 1982 |

## 10. Šta treba od vlasnika

| Pitanje | Predlog |
| --- | --- |
| Koja opcija | F (zemlja i avantura), počev od poglavlja 1 i 2 avanture; D ili E ako treba manje |
| Ime | Zemlja *Zaludija*; avantura *Zaludija: Pisar i pečat*; igra odluka *Čuvajte se sebe* (EN *Futilia*, *Futilia: The Clerk and the Stamp*, *Beware of Yourselves*) |
| Gde u roadmapu | Nova tema u [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md), posle teme 8, sa brojevima od prvog slobodnog |
