# Igra po Domanoviću, Nušiću i Rajsu za 1.3: predlog

[English](SATIRE-GAME-1.3-PROPOSAL.md) · **Srpski** · Predlog, 30. decembar 2026 · **Čeka odluku vlasnika**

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

## 8. Prava i tekstovi

| Pitanje | Stanje | Šta radimo |
| --- | --- | --- |
| Originalni tekstovi | Domanović (umro 1908), Nušić (1938) i Rajs (1929) su u **javnom domenu** u Srbiji i EU (70 godina posle smrti autora, ZASP) | I pored toga **prepričavamo, ne citiramo**: sve scene i rečenice pišemo mi. Iz dela uzimamo samo naslove (u zaslugama i *Inspired by*) i ideje |
| Savremena izdanja i prevodi | Priređivački tekstovi, napomene, ilustracije i **engleski prevodi** mogu imati svoja prava | Ne koristimo ih. Engleska verzija igre je naš prevod našeg srpskog teksta |
| Filmovi, serije, predstave po delima | Imaju svoja prava (scenario, glumci, muzika, slike) | Ništa iz adaptacija: ni kadar, ni muzika, ni izgled likova |
| Imena likova iz drama | Slobodna, ali vezana za poznate adaptacije | Svi likovi su naši i imaju naša imena |
| Rajs kao stvarna osoba | Istorijska ličnost, poštovan u Srbiji | Ne pojavljuje se kao lik ni karikatura; u igri je izmišljeni „Doktor iz Lozane”, a Rajs i njegovo delo stoje u zaslugama |
| Osetljivost | Satira o vlasti i manama društva | Bez stvarnih živih političara, stranaka i današnjih događaja; bez podsmeha drugim narodima; zemlja i palanka su izmišljene |
| *Mućke* | Uskršnje jaje *Milioneri* (1020) pripada OS-u, zasluga BBC 1981 | U ovoj igri nema rečenica, likova ni muzike iz *Mućki* |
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

## 10. Šta treba od vlasnika

| Pitanje | Predlog |
| --- | --- |
| Koja opcija | D, sa činom 1 kao prvim buildom |
| Ime | *Čuvajte se sebe* (EN *Beware of Yourselves*); druga mogućnost *Stradija* |
| Gde u roadmapu | Nova tema u [ROADMAP-1.3.sr.md](ROADMAP-1.3.sr.md), posle teme 8, sa brojevima od prvog slobodnog |
