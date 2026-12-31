# Odličja i prva test igra: Neo ti daje trofeje, Arena 22 ih proverava (koraci 1378 do 1388)

[English](ACHIEVEMENTS.md) · **Srpski** · **USVOJENO** (vlasnik, 24. decembar 2026: *„Usvoji sve kako je predloženo”*), plan od 24. decembra 2026

Vlasnik je tražio (24. decembar 2026): *„Posle 2.5D stola stavi jedan primer igre (inspirisan 22nd Century Gladiator-om) za kodiranje. Biće to lep test sistema. Takođe, za ovu igru, i uopšte za naše igre, pa i za korišćenje programa za rad, mogli bismo da napravimo neki sistem dostignuća. Ne sme da ometa, da se dobija prečesto ni prelako, ali da se vidi na jednom mestu (kao Steam trofeji i dostignuća na stranici profila). Treba da bude duhovit i da motiviše. Naša prva igra treba i to da testira.”* Minut kasnije: *„Takođe da se čuvaju, prenose i prikazuju u profilu korisnika. Neka vrsta personalizacije OS-a od strane korisnika, a OS nagrađuje korisnika.”* I još: *„Korišćenje raznih ikona i simbola i uz njih kratkih poruka (kao kod dostignuća u igrama na Steam-u) treba da bude osnovna ideja.”* I: *„Maskota bi mogla i da izgovori tekst (ili da ga ponovi) kad se klikne ili pređe mišem. Možemo li da koristimo prelaz mišem kao korisnu radnju u nekim programima i igrama?”*

Vlasnik je usvojio ceo plan iste večeri; otvorena pitanja iz odeljka 10 su odgovorena kako je predloženo. **Koraci 1378 i 1379 su kodirani** (24. decembar 2026, prvi deo, odeljak 11); ostali koraci su samo dokumentacija. Svaki broj rada je **procena** (1 č-m = 160 sati).

## 1. Ukratko

| Deo | Šta | Verzija | Oko |
| --- | --- | --- | --- |
| **Arena 22: Prvi dan** | Mali, završen deo Arene 22 kodiran odmah posle Sobe 2.5D (796, 798), kao **test sistema** za 2.5D biblioteku, zvuk, ulaz, režim igre i brzinu, i kao prvi korisnik odličja | 1.0 | 1,75 č-m |
| **Neo odličja** (EN *Awards*) | Jedna mala biblioteka, jedno mesto za sve (**Vitrina** na stranici profila), nagrade koje personalizuju OS, čuvaju se u rezervnoj kopiji i sele se sa tobom | 1.0 do 1.3 | 8 č-m |
| **Prelaz mišem kao radnja** | Kad pokažeš mišem na nešto, desi se nešto korisno: Dijana izgovori rečenicu odličja, programi pokažu pregled, igre pokažu na šta ciljaš; nikad jedini način; Dijanine veze sa radnjama | 1.0 | 1,25 č-m |
| **Sve zajedno** | koraci 1378 do 1388 | | **oko 11 č-m** (1.0: 7, 1.1: 2, 1.2: 1, 1.3: 1) |

Veći koraci Arene 22 ostaju gde su: demo (803, 1.2) i puna igra (971, 1.3) **rastu iz Prvog dana** umesto da kreću od nule. Korak 1157 (*Medalje, offline*, 1.3) ulazi u ovaj plan: medalje postaju Neo odličja, a 1157 sada samo povezuje svaku Neo igru sa bibliotekom (korak 1385).

## 2. Principi Neo odličja

| # | Princip | Šta znači u praksi |
| --- | --- | --- |
| P0 | **Uvek ikona i kratka rečenica** (vlasnik, 24. decembar 2026: *„Korišćenje raznih ikona i simbola i uz njih kratkih poruka, kao kod dostignuća u igrama na Steam-u, treba da bude osnovna ideja”*) | Svako odličje je **sopstvena ikona** (64 x 64 i 256 x 256, crtamo je mi u Neo izgledu, stepen se vidi po okviru: bronza, srebro, zlato, platina) plus **ime od 2 do 5 reči** plus **jedna kratka duhovita rečenica** (najviše oko 80 znakova) koja kaže šta si uradio. Kartica, Vitrina, polica u Sobi i izvoz prikazuju ista ta tri. Još neosvojeno: siva ikona i njena rečenica kao nagoveštaj; skriveno: ikona znaka pitanja i *„Tajna, istražuj dalje”* |
| P1 | **Retko** | Oko **40 odličja za ceo sistem** i **10 do 25 po igri**. U normalnom radu dobiješ jedno na nekoliko dana, ne na nekoliko minuta |
| P2 | **Zasluženo, nikad za ništa** | Nema odličja za *otvorio program*, *prijavio se*, *koristio Neo 10 sati*. Svako obeležava pravu veštinu, završen posao ili dobru naviku |
| P3 | **Tiho** | Mala kartica u uglu 4 sekunde, bez zvuka podrazumevano, bez animacije preko posla. Nikad tokom rada preko celog ekrana, poziva, snimanja, Fokusa (1185) ni *Ne uznemiravaj*: tada kartica čeka i vidiš je u Vitrini. Najviše **jedna kartica na sat**, ostale se grupišu |
| P4 | **Jedno mesto** | Sve je u **Vitrini** na stranici profila, kao Steam izlog na profilu. Nema brojača u prozorima programa, nema crvenih značkica |
| P5 | **Duhovito i ljubazno** | Svako odličje ima kratak, topao, duhovit tekst, koji pišemo mi na srpskom i engleskom (izgovara ga Dijana). Nikad ne ismeva korisnika i nikad ne pravi odličje od neuspeha |
| P6 | **Bez pritiska** | **Bez nizova dana, dnevnih prijava, odbrojavanja, „izgubićeš ga”**, bez kutija sa iznenađenjem, bez novca, bez poena za provedeno vreme. Ništa ne može da se oduzme |
| P7 | **Tvoje i offline** | Čuva se na tvom računaru, po profilu. Bez servera firme, bez naloga, bez rang-liste. Poređenje sa prijateljima samo ako ti izabereš (1386) |
| P8 | **Čuva se i seli** | U svakoj rezervnoj kopiji (Vremeplov), izvozi se kao jedan fajl, seli se na nov računar ili ponovo instaliran Neo, i vraća se tačno kakvo je bilo (1382) |
| P9 | **OS nagrađuje tebe, ti oblikuješ OS** | Odličje može da otključa **lični detalj**: pozadinu, Dijaninu odeću, set zvukova, boju Boing lopte, malu titulu ispod imena. Nagrade su samo izgled; **nijedna funkcija OS-a nikad nije zaključana iza odličja** (1381) |
| P11 | **Dijana to kaže** | Klikni na odličje, ili zadrži miš na njemu oko pola sekunde, i Dijana izgovori njegovu kratku rečenicu u oblačiću (i naglas ako je govor uključen); klikni ponovo i ona ponovi. Isto na kartici, u Vitrini i na polici u Sobi (1388) |
| P10 | **Lako na vrhu, snaga ispod** | Lako: jedan prekidač *Odličja: Isključeno / Tiho / Puno* i Vitrina. Snaga: svako odličje je tekstualni fajl, `TROPHY` u Neo DOS-u, `TROPHY` u Neo BASIC-u |

## 3. Šta se računa kao odličje

| Vrsta | Računa se | Ne računa se |
| --- | --- | --- |
| **Naučena veština** | prvi Neo BASIC program koji radi, prva skripta u Neo DOS-u, prva muzika u Produkciji, prvi obrađen video izvezen | otvaranje BASIC okruženja |
| **Završen posao** | dokument od 10 strana u Peru, foto album od 50 slika, izmiksovana pesma | kucanje, klikovi, vreme u programu |
| **Dobra navika** | prva rezervna kopija, prva rezervna kopija **vraćena** kao proba, šifrovan disk, instalirane nadogradnje | prijava svaki dan |
| **Otkriće** | skriveni kutak OS-a (uskršnja jaja, Soba iz '85, šaljiva Neo DOS komanda) | meniji koje ionako moraš da vidiš |
| **U igri** | završen dan, prolaz bez nagoveštaja, pametna pobeda, namerno smešna greška | umiranje 100 puta, ponavljanje radi poena |
| **Pomoć** | pomogao drugaru u Školskom zvonu, poslao prijavu greške iz OS-a (812), poslao prevod upstream | |

Nekoliko odličja je **skriveno** (vidi se samo *„Tajna, istražuj dalje”*) radi iznenađenja. Dečji profil ima blag skup: bez teških odličja, više otkrića, ništa o vremenu.

## 4. Stepeni

Stepeni prate sportske medalje i ime sistema:

| Stepen | EN | Koliko je teško | Koliko ih ima u sistemskom skupu | Izgled na polici |
| --- | --- | --- | --- | --- |
| **Bronza** | Bronze | prvi korak urađen kako treba | oko 20 | bronzana medalja sa Dijaninom šapom |
| **Srebro** | Silver | prava veština | oko 12 | srebrna medalja |
| **Zlato** | Gold | veliki posao ili teška pobeda | oko 6 | zlatna medalja |
| **Platina** | Platinum | sva zlata jedne oblasti, ili jedno vrlo retko delo | 1 po oblasti | mala **Boing lopta** od platine koja se okreće |

Svako odličje pokazuje i **kada** si ga osvojio i **gde** (*osvojeno na ovom računaru* ili *doneto sa drugog računara*). Nema poena za sabiranje; Vitrina pokazuje samo broj po stepenu.

## 5. Vitrina (jedna stranica profila)

| Deo | Šta vidiš |
| --- | --- |
| **Zaglavlje** | tvoje ime, sliku, titulu koju si izabrao (na primer *Majstor sa Ušća*), broj po stepenu |
| **Izlog** | tri odličja koja **ti** izabereš da se vide prva (kao Steam izlog) |
| **Police** | Sistem, Programi, Igre, Otkrića, Pomoć; svaka polica se otvara u spisak, sa osvojenim i još neosvojenim (neosvojena su siva sa nagoveštajem, skrivena su znak pitanja) |
| **Nagrade** | šta je koje odličje otključalo, sa jednim dugmetom *Koristi* (pozadina, odeća, zvukovi, boja lopte, titula) |
| **U Sobi** | u Sobi 2.5D (798) Vitrina je prava **polica na zidu**: medalje i Boing lopta stoje na njoj, klikni jednu da je pročitaš |

Gde: Neo meni › *Moji trofeji*, Podešavanja › Korisnik i profili › *Vitrina*, slika profila na Traci, Arkada › *Trofeji* za policu igara. U 1.0 postoji jedan profil; sa profilima iz 1.1 svaki profil ima svoju Vitrinu.

## 6. Arena 22: Prvi dan, prva igra i test sistema

Kratak, ceo dan u areni u **Beogradu na vodi, 2126.**, domu Arene 22 od Prvog dana do pune igre (vlasnik, 24. decembar 2026): voziš malog borbenog robota kroz **tri runde protiv dronova**, biraš **jedno poboljšanje između rundi** (oklop, drugo oružje ili brzina), a dan se završava kratkom karticom priče. Oko 15 minuta igre, može ponovo. Naša igra, naši crteži i tekst: **inspirisano** igrom Trex Warrior: 22nd Century Gladiator, ništa nije uzeto iz nje.

**Uništiva arena** (vlasnik, 24. decembar 2026): predmeti arene i pozadine (ograde, lampe, kiosci, kontejneri, staklo šetališta, čamci na pristaništu) **mogu da se unište tokom borbe**, svaki sa tri izgleda (ceo, oštećen, slomljen) i krhotinama; arena je ponovo cela na početku svakog dana. U Prvom danu ovo proverava i biblioteku: mnogo sprajtova koji se menjaju i prljavih pravougaonika odjednom.

**Mesta pune igre (971):** Beograd na vodi ostaje domaća arena; kampanja dodaje **Ušće**, **Terazije** i druga beogradska mesta, i prave **arene u gradovima koji ih imaju**: rimski amfiteatar u **Puli**, **Koloseum** u Rimu i druge (na primer Verona, Nim), sa **Viminacijumom** kod Kostolca kao srpskim rimskim. Sve crtamo mi u Neo izgledu, bez logotipa i zaštitnih znakova stvarnih firmi ili projekata.

Šta proverava u sistemu:

| Proverava | Kako |
| --- | --- |
| `neo-25dgui.library` (796) | izometrijska arena iz atlasa sprajtova, sortiranje po dubini, prljavi pravougaonici, do 60 objekata u pokretu, uništivi predmeti sa tri izgleda i krhotinama |
| Brzi put Sobe (1255 do 1257) | ista scena crtana procesorom (SIMD), OpenGL-om i Vulkan-om, vreme kadra se beleži po putu |
| Ulaz | tastatura (strelice ili W A S D, Space, Ctrl, Esc ili P; **ništa na Z ni Y**), miš, USB džojped ako drajver postoji |
| Zvuk | zvuk igre u Sonic Weapon-u, tihi prostorni zvuk ako je 797 urađen, muzika kroz Gramofon |
| Režim igre (1187) | efekti isključeni i sve vraćeno posle igre |
| Budžet brzine (919) | CI pokretanje demo režima u QEMU-u; vreme do prvog kadra i vreme kadra idu u `scripts/speed-budget.txt` |
| Pauza i snimanje | Esc pauzira, dan može da se napusti i nastavi |
| **Neo odličja (1379 do 1382)** | deset odličja za Prvi dan, kartica, Vitrina, nagrada, rezervna kopija i selidba |
| SR i EN | tekst na ćirilici i latinici od prvog builda |
| Pravi PC | red u [REAL-PC-TEST.sr.md](REAL-PC-TEST.sr.md) za WRX80 sa Arc B580 na 1920 x 1080 |

Deset odličja Prvog dana (predlog, tekstovi naši; svako ima svoju ikonu i kratku rečenicu, princip P0):

| Ikona | Odličje (SR) | Award (EN) | Stepen | Kratka rečenica (SR) | Za |
| --- | --- | --- | --- | --- | --- |
| most preko dve reke | Dobro došao na Ušće | Welcome to Ušće | Bronza | *„Dve reke, jedan robot, nula straha.”* | završena runda 1 |
| šraf i navrtka | Šrafovi i navrtke | Screws and Bolts | Bronza | *„Robot ti zahvaljuje. Tiho.”* | prvo kupljeno poboljšanje |
| sjajan čist štit | Ni ogrebotine | Not a Scratch | Srebro | *„Mama ne bi ni primetila da si izlazio.”* | runda bez oštećenja |
| puž sa šlemom | Polako, ali sigurno | Slow but Sure | Srebro | *„Polako, ali sigurno, što bi rekao deda.”* | dan završen najsporijim robotom |
| Dijanina šapa | Dijana je ponosna | Dijana Is Proud | Srebro | *„Bez nagoveštaja. Dijana maše repom.”* | dan završen bez nagoveštaja |
| detelina sa tri lista | Treća sreća | Third Time Lucky | Bronza | *„Treća sreća. Zvanično.”* | runda 3 dobijena iz trećeg pokušaja (samo jednom, šala, ne ponavljanje) |
| stub mosta | Most se drži | The Bridge Holds | Zlato | *„Težak nivo, a most još stoji.”* | dan završen na teškom nivou |
| robot podiže ruku | Bre, uspelo je! | Bre, It Worked! | Bronza | *„Bre! Prvi dan je iza tebe.”* | prvi put da je Prvi dan uopšte završen |
| TV daljinski | Na daljinski | Remote Control | Srebro | *„Kao televizor '85, ali sa laserima.”* | runda dobijena samo džojpedom |
| platinasta Boing lopta sa lovorom | Šampion Prvog dana | Champion of Day One | Platina | *„Ušće ima novog šampiona.”* | sva zlata i srebra Prvog dana |

## 6b. Prelaz mišem kao radnja (korak 1388)

Da, prelaz mišem može da bude prava radnja, uz jedno pravilo: **prelaz samo pokazuje i govori, nikad ništa ne menja ni ne briše, i sve što radi može da se dobije i klikom, tasterom i dodirom** (ekrani na dodir i mnogi tableti nemaju prelaz mišem).

| Gde | Šta radi prelaz mišem |
| --- | --- |
| Odličja | Dijana izgovori kratku rečenicu odličja; na sivom odličju nagoveštaj |
| Radni sto i Kabinet (upravljač fajlova) | posle oko pola sekunde mali pregled: prva strana dokumenta, slika, prve sekunde pesme u Gramofonu (tiho, samo ako je zvuk uključen) |
| Meniji i dugmad | kratka rečenica pomoći (na Amiga i Mac *balončić* način) u statusnoj liniji, ne preko posla |
| Traka | živa slika prozora iza dugmeta na Traci |
| Soba 2.5D | predmet ispod miša se malo podigne i pokaže ime; Dijana okrene glavu ka njemu |
| Igre | Arena 22: neprijatelj ili deo robota ispod miša pokaže ime i snagu; igre pokaži-i-klikni pokazuju ime onoga što je ispod kursora u liniji na dnu; strategije (Epski junaci) pokazuju karticu jedinice |
| Pristupačnost | **klik zadržavanjem**: drži miš mirno onoliko koliko izabereš i on klikne, za ljude koji teško pritiskaju dugme (deo ACCESS, koraci 150 do 154) |

Podešavanja: Podešavanja › Miš › *Pomoć na prelaz* Isključeno / Kratko (podrazumevano, oko 0,5 s) / Dugo (oko 1,5 s); *Klik zadržavanjem* isključen podrazumevano.

## 6c. Dijana i radnje: još veza iste vrste (deo koraka 1388)

Vlasnik (24. decembar 2026): *„Dijana čita rečenicu odličja na klik ili prelaz miša preko ikonice nekog dostignuća (ikona ima i tekst ili pored ispod sebe, ali je i Dijana saopštava). Ako imaš ukusan predlog za još takvih veza akcije i maskote a da ostaje verna principima, primeni.”* Dakle: **svaka ikona odličja uvek ima ime i kratku rečenicu ispisane pored ili ispod sebe**, a Dijana je i izgovori. Još veza, sve po istim pravilima:

**Pravila za Dijanu:** govori **samo kad je pitaš** (klik, prelaz mišem, prevlačenje na nju), **jedna kratka rečenica**, u oblačiću koji nestane za 4 sekunde; nikad ne prekida rad, nikad ne govori naglas u Fokusu, pozivu, snimanju ni igri preko celog ekrana; samo kaže, nikad ne traži da nešto uradiš i nikad ništa ne radi sama. Jedno podešavanje: Podešavanja › Dijana › *Dijana govori*: Nikad / Na klik / Na klik i prelaz (podrazumevano *Na klik*; prelaz se nudi uz odličja i Sobu).

| # | Radnja | Šta Dijana kaže (primer) | Zašto je korisno |
| --- | --- | --- | --- |
| L1 | Klik ili prelaz preko ikone odličja | njegovu kratku rečenicu; na sivom odličju nagoveštaj | ideja vlasnika, osnova svih ostalih |
| L2 | **Klik na samu Dijanu** | ponovi poslednju rečenicu koju je rekla (odličje, obaveštenje) | ništa ne propuštaš, *„reci još jednom”* |
| L3 | **Dupli klik na Dijanu** | otvori Vitrinu | jedan put do jednog mesta |
| L4 | **Prevuci fajl na Dijanu** | *„Fotka, 3 MB, sa leta 2019.”* / *„Pesma, 4 minuta, Gramofon je zna.”* | prijateljsko *Šta je ovo?*, samo čita |
| L5 | Prelaz preko ikone rezervne kopije na Traci | *„Poslednja kopija: juče u 21:40. Sve je u redu.”* | mirna provera bez otvaranja programa |
| L6 | Prelaz preko **?** u poruci o grešci (Grim Reaper / Guru) | greška u jednoj jednostavnoj rečenici | manje straha od grešaka |
| L7 | Prelaz preko izbora između rundi u Areni 22 | jedan savet: *„Oklop pomaže kad su dronovi brzi.”* | igra sama uči, bez uputstva |
| L8 | U Sobi, prelaz preko predmeta | okrene glavu ka njemu i kaže njegovo ime | Soba deluje živo, tiho |

Ideje koje **ne** uzimamo, jer krše principe: Dijana koja sama iskače sa savetima (greška Clippy-ja, Microsoft Office 97), Dijana koja komentariše koliko dugo radiš, zvuk na svaki prelaz.

## 7. Srpski ugao

- Biblioteka i Vitrina na srpskom koriste reč **Odličja** (ćirilica i latinica), a na engleskom **Awards**; Neo DOS zna i `TROPHY` i `ODLICJA`.
- Imena sistemskih odličja sa domaćim duhom, na primer: *Piši kao što govoriš* (prvi dokument napisan ćirilicom, po Vuku Karadžiću), *Domaćin* (prva rezervna kopija vraćena kao proba), *Galaksija se budi* (prvi Galaksija program pokrenut u Arkadi), *Bre, radi!* (prvi Neo BASIC program), *Kafanski DJ* (cela Gramofon lista izmiksovana u Produkciji), *Majstor sa Ušća* (titula iz Arene 22).
- Skup nagrada od kuće: pirotski ćilim kao pozadina, Dijana u šajkači, set zvukova *Kafana i kolo*, Boing lopta u zelenoj boji Galaksije.
- Arena 22 je u Beogradu na vodi od Prvog dana do pune igre, sa Savom, mostovima i starim gradom preko reke u pozadini; puna igra dodaje Ušće, Terazije, Pulu, Rim i Viminacijum.

## 8. Koraci 1378 do 1387

Svaki korak ima ulaz u GUI-ju sa grafičkim izlazom, Neo DOS komandu i Neo BASIC naredbu, i red za krajnjeg korisnika i red za naprednog korisnika.

| Korak | Šta | DOS / GUI / BASIC | Krajnji / napredni korisnik | Inspirisano (izvor, platforma, godina) | Verzija | Oko |
| --- | --- | --- | --- | --- | --- | --- |
| 1378 | **Arena 22: Prvi dan** u Beogradu na vodi, sa uništivom arenom, kratak završen deo Arene 22 i test sistema za 2.5D biblioteku, zvuk, ulaz, režim igre, budžet brzine i odličja (odeljak 6); kodira se odmah posle 796 i 798; 803 i 971 rastu iz njega | Arkada › Neo igre › *Arena 22: Prvi dan*; Neo meni › Igre; `ARENA22`; BASIC `RUN "ARENA22"` | igra se za 15 minuta / izveštaj o brzini po putu crtanja, `ARENA22 BENCH` | Trex Warrior: 22nd Century Gladiator (Thalion, Amiga i Atari ST, 1991); uništiva scena iz Rampage-a (Bally Midway, automat, 1986) | 1.0 (posle 798) | 1,75 č-m |
| 1379 | **`neo-trophy.library`** (alias `trophy.library`): opisi odličja kao tekstualni fajlovi u `TROPHIES:` (ikona, ime, kratka rečenica na SR i EN, stepen, pravilo; princip P0), događaji otključavanja iz programa i igara, stepeni, skrivena odličja, tiha kartica sa pravilom jedna na sat i čekanjem u Fokusu i *Ne uznemiravaj*, prekidač *Isključeno / Tiho / Puno* | Podešavanja › Korisnik i profili › *Odličja*; `TROPHY LIST`, `TROPHY MODE QUIET`; BASIC `TROPHY UNLOCK "id"` | jedan prekidač / opisi i pravila kao fajlovi, ENVARC:trophy | Xbox 360 dostignuća (Microsoft, 2005); PlayStation trofeji (Sony, PS3, 2008); Amiga deljene biblioteke (AmigaOS 1.0, 1985) | 1.0 | 1,5 č-m |
| 1380 | **Vitrina** na stranici profila: zaglavlje, izlog od tri, police ikona sa imenima i kratkim rečenicama, nagrade; prvi skup ikona (sistem i Prvi dan, oko 50 ikona, crtamo ih mi); polica na zidu u Sobi (798) | Neo meni › *Moji trofeji*; Traka › slika profila; `TROPHY SHOW`; BASIC `TROPHY SHOW` | jedna stranica / filter, sortiranje, `TROPHY LIST SHELF games` | Steam izlog na profilu i ikone dostignuća (Valve, 2007 i kasnije); Xbox 360 gamercard (Microsoft, 2005) | 1.0 | 1,25 č-m |
| 1381 | **Nagrade koje personalizuju OS**: pozadine, Dijanina odeća, setovi zvukova, boje lopte, titula ispod imena; samo izgled, nikad funkcija | Vitrina › *Nagrade* › *Koristi*; `TROPHY REWARD USE <id>` | jedno dugme / nagrade su paketi izgleda u `LOOKS:` koje možeš da menjaš | Activision zakrpe slane poštom za rekorde (Atari 2600, rane 1980-e, *treba proveriti*); Steam pozadine profila (Valve, 2014) | 1.0 | 0,75 č-m |
| 1382 | **Čuva se i seli**: odličja u svakoj Vremeplov rezervnoj kopiji, izvoz u jedan fajl i uvoz na drugom računaru ili ponovo instaliranom Neu, oznaka *osvojeno ovde / doneto sa drugog računara*; u 1.1 po profilu | Vitrina › *Sačuvaj* i *Donesi iz fajla*; `TROPHY EXPORT TO <fajl>`, `TROPHY IMPORT <fajl>` | dva dugmeta / običan tekstualni fajl koji možeš da pročitaš | izvoz Mozga (896, Neo); memorijske kartice (PlayStation, 1995) | 1.0 | 0,5 č-m |
| 1383 | **Odličja u sistemu i programima**: oko 40 za veštinu, posao, dobre navike, otkrića i pomoć u Peru, NeoPhoto-u, NeoFilm-u, Gramofonu, Neo DOS-u, Neo BASIC-u, rezervnim kopijama i Pomoći; bez vremena, bez nizova | police *Sistem* i *Programi* u Vitrini; `TROPHY LIST SYSTEM` | tiho podrazumevano / izmeni ili isključi bilo koju policu | Microsoft Office eksperiment sa dostignućima *Ribbon Hero* (Microsoft, 2010, *treba proveriti*); Amiga *Guru* šale kao otkrića (Neo) | 1.1 | 1,5 č-m |
| 1384 | **Odličja za druge programe**: program drugog izdavača donosi svoja odličja kao jedan tekstualni fajl; Application SDK to opisuje; Vitrina pokazuje izdavača | SDK › *Odličja*; `TROPHY CHECK <fajl>` | ništa ne treba raditi / napiši svoja odličja za svoju BASIC igru | Steamworks dostignuća (Valve, 2007); Game Center (Apple, iOS, 2010) | 1.1 | 0,5 č-m |
| 1385 | **Svaka Neo igra koristi biblioteku**: `neo-game.library` povezuje svaku igru iz 924 do 971 i kasnije sa `neo-trophy.library`; ovo postaje korak 1157; 10 do 25 odličja po igri, pločice u Arkadi pokazuju broj | Arkada › pločica igre; `GAME MEDALS` | samo od sebe / fajlovi po igri | RetroAchievements skupovi (zajednica, 2012) | 1.3 | 0,5 č-m |
| 1386 | **Poređenje sa prijateljima, samo ako izabereš**: pokaži Vitrinu prijatelju preko LAN-a ili interneta kroz `neo-netgame.library` (1370, 1371), ili kao sliku ili HTML stranicu; nikad javna lista; dečji profil samo uz „da” roditelja | Vitrina › *Pokaži prijatelju*; `TROPHY SHARE` | jedno dugme / izvoz kao HTML | Xbox Live poređenje sa prijateljima (Microsoft, 2005); LAN žurke (1990-e) | 1.3 (sa 1370) | 0,5 č-m |
| 1387 | **RetroAchievements u Arkadi, po izboru**: za tvoje retro igre u emulatorima, kroz slobodnu biblioteku `rcheevos` (licenca *treba proveriti*, očekuje se MIT), sa **tvojim** RetroAchievements nalogom; isključeno podrazumevano, jedini deo koji priča sa spoljnim serverom, i to samo kad ga uključiš | Arkada › Podešavanja › *RetroAchievements*; `ARCADE RA ON` | isključeno / hardcore režim | RetroAchievements (zajednica, 2012); rcheevos (RetroAchievements, 2018, *treba proveriti*) | 1.2 | 1 č-m |
| 1388 | **Prelaz mišem kao radnja**: servis za prelaz u Neo Kit-u (`neo-ui.library`) za preglede, rečenice pomoći, imena u Sobi i u igrama, Dijanu koja izgovori rečenicu odličja na klik ili prelaz i veze L1 do L8 iz odeljka 6c (klik na Dijanu ponavlja, dupli klik otvara Vitrinu, fajl prevučen na nju se opiše), klik zadržavanjem za ACCESS; prelaz samo pokazuje, nikad ne menja; isto dostupno klikom, tasterom i dodirom | Podešavanja › Miš › *Pomoć na prelaz*, *Klik zadržavanjem*; `PREFS MOUSE HOVER SHORT`, `PREFS MOUSE DWELL ON`; BASIC `ON HOVER GOSUB` | pola sekunde, i pokaže / kašnjenje, šta se pokazuje, po programu, CI provera *Prelaz ima taster* | Balloon Help (Apple, System 7, 1991); linija sa imenom predmeta ispod kursora u SCUMM igrama (LucasArts, Maniac Mansion, 1987); sličice na traci zadataka (Windows 7, 2009); klik zadržavanjem (GNOME Mousetweaks, oko 2008, *treba proveriti*); spuštanje na AppIcon u Workbench-u (AmigaOS 2.0, 1990); upozorenje: Clippy (Microsoft Office 97, 1997) | 1.0 | 1,25 č-m |
| | | | | | | **oko 11 č-m** |

## 9. Poboljšanja za krajnjeg korisnika i za prilagođavanje (stalno pravilo)

| Za krajnjeg korisnika | Za prilagođavanje |
| --- | --- |
| Jedan prekidač *Isključeno / Tiho / Puno*, tiho podrazumevano | Svaka polica uključena ili isključena; mesto i trajanje kartice |
| Propuštena kartica se nikad ne gubi, čeka u Vitrini | Biraš tri odličja za izlog i svoju titulu |
| Nagoveštaji za neosvojena odličja, pa usput učiš OS | Pišeš svoja odličja za svoje BASIC programe i igre (`TROPHIES:`) |
| Blag skup za decu | Paketi izgleda iz nagrada su fajlovi koje možeš da menjaš i deliš |

## 10. Otvorena pitanja za vlasnika

| # | Pitanje | Predlog |
| --- | --- | --- |
| Q1 | Da li je Arena 22: Prvi dan u 1.0, odmah posle Sobe? | Da, kao korak 1378 (1,5 č-m), da Soba dobije pravi test |
| Q2 | Da li su biblioteka i Vitrina u 1.0, ili tek sa igrama u 1.3? | 1.0 za 1379 do 1382, da Prvi dan može da ih testira; programi u 1.1 |
| Q3 | RetroAchievements (spoljni server, po izboru) ili ne? | Da, u 1.2, isključeno podrazumevano, sa korisnikovim nalogom |
| Q4 | Srpsko ime: *Odličja*, *Trofeji* ili *Priznanja*? | *Odličja* na srpskom, *Awards* na engleskom |

## 11. Šta je kodirano (24. decembar 2026, koraci 1378 i 1379)

Vlasnik je pristao da se koraci 1378 i 1379 kodiraju 24. decembra 2026 (*„Slažem se”*). Ovo je prvi deo: igra se igra od početka do kraja, a svako odličje je svoja ikona, ime i kratka rečenica, čuva se na disku i seli na drugi računar.

| Deo | Gde | Šta radi |
| --- | --- | --- |
| `neo-trophy.library` (alias `trophy.library`) | `user/neo-trophy` | Deset odličja Prvog dana sa sopstvenim ikonama nacrtanim od linija i krugova (okviri bronza, srebro, zlato, platina; sive dok nisu osvojene; znak pitanja za tajno), imena i kratke rečenice SR i EN; prekidač *Isključeno / Tiho / Puno*; pravilo kartice (najviše jedna na sat u Tiho, nijedna u Fokusu ili *Ne uznemiravaj*, odličje tada čeka označeno kao novo); knjiga odličja kao običan tekstualni fajl (`NEO-TROPHIES 1`, jedan red po odličju: id, vreme, *here* ili *brought*); izvoz i uvoz koji čuvaju ono što već postoji; sopstvena odličja, jedan red svako (`award <id> <stepen> [ikona] \| ime sr \| ime en \| rečenica sr \| rečenica en [\| savet sr \| savet en]`); Šampion Prvog dana stiže sam kad su tu sva zlatna i srebrna koja mogu da se osvoje. 7 testova |
| Pravila i crtanje igre | `user/neo-arena22` | Beograd na vodi 2126: Sava, pristan sa čamcima, staklo šetališta, lampe, kiosci, kontejneri i barijere (24 predmeta, svaki sa tri izgleda i krhotinama, opet celi svakog dana); tri robota (Vrabac brz, Lala srednji, Puž spor i jak), običan i težak nivo, tri runde dronova (narandžasti pucaju), nadogradnja između rundi sa Dijaninim savetom za izbor ispred (veza L7), saveti (H), pauza, kartica sa pričom, odličja dana sa ikonama; demo igra sam posle 6 sekundi na naslovu; izometrijsko crtanje sa redom po dubini za do 117 objekata. 7 testova |
| Program | `C:arena22` | Prozor 640 x 400; strelice ili W A S D, Space, Ctrl+Space ili X, H, Esc ili P, J za jezik, L za nivo, 1 do 3; **ništa na Z ili Y**; klik bira na naslovu i kod nadogradnji, a u rundi nišani i puca (od 25. decembra 2026, uz M za zvuk); 50 otkucaja igre u sekundi; sam se zatvara posle dva minuta bez dodira na naslovu ili odličjima |
| Neo DOS | `TROPHY`, SR `ODLICJA`; `ARENA22` | `TROPHY [LIST]`, `TROPHY SAY <id>`, `TROPHY MODE OFF\|QUIET\|FULL` (SR `ISKLJUCENO\|TIHO\|PUNO`), `TROPHY UNLOCK <id>` (samo sopstvena; ugrađeno se zaslužuje u igri), `TROPHY EXPORT [TO] <fajl>`, `TROPHY IMPORT <fajl>`, `TROPHY CHECK <fajl>`, `TROPHY OPTIONS`; `ARENA22` (igra, režim igre uz GAMEMODE AUTO, odličja dana na kraju), `ARENA22 BENCH` (300 slika dema u prozoru: slika u sekundi, prva slika, najviše objekata), `ARENA22 SIM [s]` (demo bez ekrana), `ARENA22 AWARDS`; PREFS navodi *Odličja* pod Profil korisnika |
| Neo BASIC | `TROPHY`, `ODLICJA`, `ARENA22` | `TROPHY UNLOCK "moja.prva"`, `TROPHY LIST`, `ARENA22 BENCH`: reči idu u Neo DOS kako su otkucane |
| Radni sto | kartica, Podešavanja, meni | Kartica odličja ispod obaveštenja (ikona u okviru, stepen, ime, rečenica, 4 sekunde); klik na nju i Dijana izgovori rečenicu, ponovo sa svakim klikom (veza L1); Podešavanja › Korisnik i profili: *Odličja Isključeno / Tiho / Puno* i *Moja odličja*; Programi › **Igre i odličja**: Arena 22: Prvi dan, Moja odličja (TROPHY) i proba brzine kao stručna stavka; Više opcija… vodi u prozor Podešavanja kao za svaki meni (Opšti GUI princip) |
| Testovi | CI | 14 testova biblioteka i jedan test Neo BASIC-a; četiri boota u QEMU-u: spisak, prekidač, SIM, BENCH u prozoru (oko 300 slika u sekundi u QEMU-u), ugrađeno odličje koje ne može da se otkuca, sopstveno odličje koje je upisao Neo BASIC, osvojeno jednom a ne dvaput, sačuvano na disku i izvezeno, srpski, Dijana i meni; i igra otvorena, pokrenuta, pauzirana i napuštena tastaturom |

### 11.1 Zvuk i biblioteka 2.5D (25. decembar 2026, koraci 796 i 797, prvi deo)

Vlasnik je tražio (25. decembar 2026, *„Dodaj zvuk u igri i 2.5D biblioteku”*). Prvi dan sada crta kroz `neo-25dgui.library` i zvuči kroz `neo-3dsound.library`, prve delove koraka 796 i 797.

| Deo | Gde | Šta radi |
| --- | --- | --- |
| `neo-25dgui.library` (796) | `user/neo-25dgui` | Izometrijska mreža (`Iso`: svet u ekran i nazad, pločica ispod miša), sortiranje po dubini (`Depth`, daleko prvo, stabilno), klik na predmet (`Picks`, pobeđuje onaj spreda), prljavi pravougaonici (`Dirty`, spajaju se, jedan okvir kad ih je previše), sprajtovi kao impostori (`Sprite`, nacrtan jednom, pa kopiran kroz `Paint::blit`), Voxel Space brda (`Terrain`, diamond-square iz semena, crtano kolonu po kolonu, bliže brdo skriva dalje); samo softver, GPU klasa 0, bez alokacije, 7 testova |
| `neo-3dsound.library` (797) | `user/neo-3dsound` | Zvuk ima mesto, slušalac mesto i pravac gledanja: dalje je tiše, levo i desno sa jednakom snagom; na **slušalicama** jednostavan model glave (dalje uvo čuje do 0,6 ms kasnije, tiše i tuplje, iza tebe još tuplje; model, ne izmeren HRTF, oni dolaze sa 839); mikser od 16 zvukova; osam zvukova igara napravljenih od brojeva (pucanj, pucanj drona, udarac, lom, eksplozija, pogodak u tebe, dobijena runda, odličje); 6 testova |
| Kernel | `hardware` poziv 49 | Stereo miks programa, 16 bita, 24 kHz, do 0,9 s, **bez čekanja**: zamenjuje ono što svira (HD Audio: tok krene i tajmer ga zaustavi; USB zvuk: red se zameni), pa igra šalje ceo miks od sada svaki put kad počne neki zvuk, a repovi starijih zvukova su u njemu. Svaki program sme da pusti svoj zvuk, kao što svaki program sme da otvori prozor |
| Arena 22 | `C:arena22` | Crta kroz biblioteku (mreža, sortiranje po dubini, zamagljena brda iza starog grada u Voxel Space-u), **klik u rundi nišani u tačku poda ispod miša i puca**, svaki pucanj, pogodak, lom, eksplozija, pogodak u tebe, dobijena runda i odličje čuje se tamo gde se desilo, slušalac je tvoj robot; **M** menja Isključen / Zvučnici / Slušalice u igri; `ARENA22 BENCH` meri i 10 miksova svih osam zvukova |
| Neo DOS | `GAMESOUND`, SR `ZVUKIGRE` | `GAMESOUND OFF\|SPEAKERS\|HEADPHONES` (SR `ISKLJUCENO\|ZVUCNICI\|SLUSALICE`), `GAMESOUND VOLUME 0-100` (SR `GLASNOCA`), `GAMESOUND TEST` (SR `PROBA`: pucanj levo, ispred, pa desno), `GAMESOUND OPTIONS`; čuva se u `ENVARC:gamesound` i `ENVARC:gamevolume`; PREFS navodi oba pod Profil korisnika |
| Neo BASIC | `GAMESOUND`, `ZVUKIGRE` | `GAMESOUND HEADPHONES`, `ZVUKIGRE GLASNOCA 50`: reči idu u Neo DOS |
| Radni sto | Podešavanja, meni | Podešavanja › Korisnik i profili: *Zvuk igara Isključen / Zvučnici / Slušalice* (tri dugmeta) i *Glasnoća igara* (klizač), prikazano kako ih Neo DOS čuva (oznaka stola 52); Programi › Igre i odličja: *Proba zvuka igara*, *slušalice*, *zvučnici* i *isključen* kao stručna stavka; Više opcija… vodi u prozor Podešavanja (Opšti GUI princip) |
| Testovi | CI | 7 + 6 testova biblioteka, testovi Arene 22 sada proveravaju i da se čuje svaka vrsta trenutka i da je demo nem, i klik koji nišani; jedan boot u QEMU-u snima zvuk u WAV: `GAMESOUND TEST` ide sleva nadesno, BENCH meri mikser, Neo BASIC podešava zvuk |

Džojped za *Na daljinski* dolazi sa koracima 1391 i 1393 (1.1, [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md)), koji rade za Arenu 22, sve igre u sistemu i Arkadu.

**Još nije, rečeno otvoreno:**

- Soba (798) još nije kodirana. Prvi dan crta celu sliku svakog otkucaja preko procesora; biblioteka ima prljave pravougaonike i sprajtove, ali ih igra još ne koristi, a putevi OpenGL i Vulkan (1255 do 1257, faze za Arc u 1394) dolaze kasnije.
- Još nema drajvera za džojped (koraci 1391 i 1393, 1.1), pa *Na daljinski* još ne može da se osvoji; Šampion Prvog dana ga ne čeka. Zvuk igre još nema muziku, a model glave nije izmeren HRTF.
- Prozor programa dobija klikove i tastere, ali ne i pomeranje miša, pa Dijanin savet između rundi prati izbor napravljen tasterima ili klikom; pravi prelaz mišem je korak 1388.
- Sopstvena odličja se za sada pokazuju kao obično obaveštenje; njihova ikona na kartici, Vitrina (1380), nagrade (1381) i provera rezervne kopije (1382) dolaze sa svojim koracima. Izvoz i uvoz, i oznaka *ovde / doneto*, već postoje.
- `TROPHIES:` još nije assign; fajlovi su u `DH0:trophies/`.
- Dan napušten sa Esc se ne čuva za sledeći start.

### 11.2 Arena 22 u 3D, po uzoru na original (31. decembar 2026, koraci 1630 do 1635, prioritet)

Vlasnik je testirao S-184 (31. decembar 2026): *„Arena 22 je daleko od uzora, Trexx Warriora, igra treba da bude droid full 3D vektorska igra a ne izometrijska pucačina“*, pa onda: *„Originalna igra se igrala mišem, ja bih zadržao i miš i tastaturu. Dodaj ove korake kao prioritet u roadmap.“* Pogledali smo longplay snimke uzora (Amiga, 1991): pogled iz kabine robota, puni 3D poligoni, nebo u zalasku sa suncem, ravna arena sa sivim zidovima, droidi kao vektorska tela i lopte, a dole kokpit sa spiskom neprijatelja, radarom i trakama TEMP / SHIELD / SPEED; jastučići na podu za skok, štit i šiljke. Prepravka ostaje **naša** igra, naš izgled, naša imena i tekst; ništa nije uzeto iz originala.

![Arena 22 u 3D, prikaz plana](img/arena22/arena22-3d-prikaz-sr.png)

*Prikaz plana, nacrtan za ovu stranu; nije snimak iz igre.*

![Arena 22 iz kokpita, runda 99](img/arena22/arena22-runda99-sr.png)

*Snimak iz igre u virtuelnoj mašini, runda 99.*

| Korak | Šta | DOS / GUI / BASIC | Inspirisano | Verzija | Veličina | Stanje |
| --- | --- | --- | --- | --- | --- | --- |
| 1630 | (kodirano, runda 99, REAL-PC-TEST 4fy) **`neo-3dgui.library`, prvi softverski deo** (početak koraka 799, pomeren u 1.0 zbog igre): kamera (mesto, okret, visina oka), puni ravni poligoni osvetljeni suncem, sečenje kod kamere (bliska ravan), sortiranje po dubini, okrenute strane se ne crtaju, lopte kao diskovi, nebo u trakama i pod sa mrežom, crta se kroz isti `Paint` kao biblioteka 2.5D, GPU klasa 0, bez alokacije; GL i Vulkan putevi ostaju u 1255 do 1257 | `ARENA22 BENCH` broji i poligone; u prozoru programa | Trex Warrior (Thalion, Amiga, 1991); Elite (BBC Micro, 1984); Starglider 2 (Argonaut, Amiga, 1988) | 1.0, **prioritet** | 1,5 č-m | kodirano (runda 99) |
| 1631 | (kodirano, runda 99, REAL-PC-TEST 4fy) **Arena 22 u prvom licu**: pogled iz kabine robota na Beogradu na vodi 2126. (Sava i stari grad iza zida, kule iza tebe, nebo u zalasku), kokpit sa spiskom **Neprijatelji**, **radarom** koji se okreće sa tobom, trakama **TEMP** (top se greje i mora da se ohladi), **ŠTIT** i **BRZINA**, poruke na sredini pogleda; tri naša droida: **Bumbar** (brz, udara), **Stršljen** (leti i ispaljuje spore rakete koje te prate), **Oklopnik** (spor, tri pogotka); jastučići na podu: **Skok** (preko barijera), **Štit** (popravi tri crtice, pa se puni 15 sekundi), **Šiljci** (bole); 24 predmeta kao 3D tela sa po tri izgleda, i dalje rušiva; runde, nadogradnje, kartica sa pričom, deset odličja, zvuk na mestu u areni, `ARENA22 SIM` i `BENCH` ostaju | `ARENA22`; Programi › Igre i odličja › Arena 22; `ARENA22` iz Neo BASIC-a | Trex Warrior (Thalion, Amiga i Atari ST, 1991); Battlezone (Atari, arkada, 1980); Rampage (Bally Midway, arkada, 1986) za rušivu scenu | 1.0, **prioritet** | 2 č-m | kodirano (runda 99) |
| 1632 | (kodirano, runda 99, REAL-PC-TEST 4fy; džojped čeka 1391 i 1393) **I miš i tastatura** (vlasnik, 31. decembar 2026): prozor dobija **pomeranje miša** (novi događaj prozora, pokazivač ostaje u igri dok igraš, Esc ga pušta): pomeranje miša okreće robota kao u originalu, levo dugme puca, desno drugo oružje; **tastatura ostaje potpuna**: strelice ili W / S napred i nazad, A / D okret, Q / E bočno, Space puca, X drugo oružje, ništa na Z ni Y; Podešavanja › Igre: brzina miša, obrnut miš, *Samo miš / Samo tastatura / Oba* (tri dugmeta, *Oba* podrazumevano); isto mapiranje kasnije i za džojped (1391, 1393) | `ARENA22 MIS SPORO\|NORMALNO\|BRZO` (EN `ARENA22 MOUSE SLOW\|NORMAL\|FAST`), `ARENA22 MIS OBRNUTO DA\|NE`; Podešavanja › Igre; Neo BASIC prosleđuje reči | Trex Warrior (upravljanje mišem, 1991); pogled mišem u Marathon-u (Bungie, Macintosh, 1994) | 1.0, **prioritet** | 1 č-m | kodirano (runda 99) |
| 1633 | (kodirano sopstvenim proračunom u celim brojevima umesto Rapier-a, koji traži jedinicu za decimalne brojeve i dodelu memorije, a Neo programi ih nemaju; runda 99, REAL-PC-TEST 4fy) **Prava fizika u areni** (vlasnik, 31. decembar 2026: fizika u 1.0): Rapier (Rust, MIT / Apache-2.0) ispod Arene 22: krhotine koje se odbijaju i kotrljaju, predmeti koji padaju, prevrću se i guraju jedan drugog, barijere koje odlete, droidi koje eksplozija odbaci, robot koji sa jastučića za skok doskoči sa težinom; isto u oba izgleda, radi na procesoru bez GPU drajvera, stalni korak 50 puta u sekundi, pa `ARENA22 SIM` igra isto na svakom PC-ju | `ARENA22 SIM` broji tela; Podešavanja › Igre › *Fizika Jednostavna / Puna*; Neo BASIC prosleđuje reči | Rapier (Dimforge, 2020); Havok u Half-Life 2 (Valve, 2004) | 1.0, uz 1631 | 1,5 č-m | kodirano (runda 99) |
| 1634 | **Moderan izgled: teksture** (1.2): prekidač *Klasično / Moderno* u Podešavanja › Igre, *Klasično* (ravni vektorski poligoni, verno uzoru) ostaje podrazumevano; *Moderno* stavlja teksture na pod, zidove, predmete i droide (naša CC0 grafika u Neo izgledu), prvo softverski u `neo-3dgui` (na sporijim PC-jevima samo pod), pa na GPU-u | Podešavanja › Igre › *Izgled Klasično / Moderno*; `ARENA22 IZGLED KLASICNO\|MODERNO` | Quake (id Software, 1996); Descent (Parallax, 1995) | 1.2, posle 1255 do 1257 | 1,5 č-m | planirano |
| 1635 | **Moderan izgled: Vulkan efekti** (1.2): senke, Sava koja odražava zalazak, hici koji sijaju, dim i varnice, bloom, izmaglica u sumrak, preko Vulkana na Mesa-i kad postoji GPU drajver (prvo Arc, 1260 i 1394, pa NVIDIA i AMD); na GPU klasi 0 i 1 sam se vraća na *Klasično* | `ARENA22 BENCH` meri oba izgleda; Podešavanja › Igre › *Efekti* (sa profilima efekata Isključeno / Mirno / Puno) | Doom 3 (id Software, 2004); vkQuake (2016) | 1.2, posle 1255 do 1257 i Arc drajvera | 2 č-m | planirano |
| 1636 | **Decimalni brojevi i memorija za Neo programe** (1.1): ono što Rapier traži pre svega | Program kome ponestane memorije to jasno kaže | AmigaOS `AllocMem` (Commodore, 1985) | 1.1 | 1 č-m | planirano |
| 1637 | **Rapier ispod Arene 22** (1.2, posle 829 i 1636): kule koje padaju, zidovi koji se lome, šarke, droidi koji se prevrću; naš proračun ostaje podrazumevan | `ARENA22 FIZIKA RAPIER`; Podešavanja › Igre › Fizika; BASIC ista komanda | Half-Life 2 (Valve, 2004); Red Faction (Volition, 2001) | 1.2 | 1,5 č-m | planirano |

Ukupno **12 č-m**: 1630 do 1633 u 1.0 (**6 č-m**), 1636 u 1.1 (**1 č-m**) i 1637 u 1.2 (**1,5 č-m**, Rapier za kasnije, reč vlasnika), 1634 i 1635 u 1.2 (**3,5 č-m**, *Moderan* izgled, posle Vulkan puta); koraci za 1.0 idu ispred ostalih koraka za igre (vlasnik: *„kao prioritet“*). Redosled: 1630, pa 1631, 1632 i 1633 zajedno u jednoj rundi, uz stavku u REAL-PC-TEST za WRX80. Izometrijsko crtanje Prvog dana ostaje u `neo-25dgui.library` za Sobu (798) i 2.5D igre u Arkadi; sama Arena 22 postaje 3D igra. Koraci 803 (1.2) i 971 (1.3) rastu iz ove 3D igre: više dana, krediti i prodavnica oružja između dana, gradske arene.

**Krajnji korisnik:** igra izgleda i igra se kao uzor, mišem ili tasterima, kako je lakše. **Prilagođavanje:** brzina i smer miša, tri izbora upravljanja, zvuk na zvučnicima ili slušalicama. **Srpski ugao:** Sava i Kalemegdan u zalasku viđeni iz kabine, droidi sa srpskim imenima (*Bumbar*, *Stršljen*, *Oklopnik*).

### 11.3 Arena 22 raste: droidi, oružja, rušenje, fizika, nadogradnje, zvuk (31. decembar 2026, koraci 1639 do 1646, planirano)

Vlasnik: *„Upiši sve“*. Samo dokumentacija; puna tabela sa redovima za krajnjeg korisnika i prilagođavanje je u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), odeljak *Arena 22: više droida i oružja*.

| Korak | Šta | DOS / GUI / BASIC | Verzija | Veličina |
| --- | --- | --- | --- | --- |
| 1639 | Još četiri droida: *Osa* (roj), *Kornjača* (štit spreda), *Krtica* (ispod poda), *Pauk* (zidovi, mine); jedna nova vrsta svake runde | `ARENA22 DROIDI`; Podešavanja › Igre › Arena 22 › Droidi; BASIC isto | 1.0 | 2 č-m |
| 1640 | Pet oružja (Top, Talas, Sačmara, Navođene rakete, Zrak), jedno novo svake runde; tasteri 1 do 5 i točkić miša | `ARENA22 ORUZJE`; Podešavanja › Igre › Arena 22 › Oružja | 1.0 | 2 č-m |
| 1641 | Ruše se zidovi, stubovi i prozori; srušeno ostaje do kraja runde; *Rušenje Isključeno / Malo / Sve* | Podešavanja › Igre › Arena 22; `ARENA22 SIM` daje isti ishod | 1.0 | 2 č-m |
| 1642 | Više našeg proračuna fizike: težina i proklizavanje, eksplozija koja slabi sa daljinom i lanci, olupine kao zaklon, pljusak u Savi | Podešavanja › Igre › Fizika | 1.0 | 1,5 č-m |
| 1643 | Fizika u 1.2 posle Rapier-a: voda, vetar, tkanina, meki delovi, krateri | Napredna podešavanja; `ARENA22 BENCH` | 1.2 | 2 č-m |
| 1644 | Ekran nadogradnje čeka tebe, jedna od tri kartice iz dvanaest, proba novog oružja, jedno *Izvuci ponovo* po danu | `ARENA22 NADOGRADNJA`; tasteri 1 / 2 / 3, miš | 1.0 | 1 č-m |
| 1645 | Svoj zvuk za svakog droida i svako oružje, u prostoru, *Zvuk na ekranu* za one koji ne čuju, jačina po grupi | grupe u `ZVUKIGRE`; Podešavanja › Igre › Zvuk | 1.0 | 1,5 č-m |
| 1646 | Radionica arene: tvoje runde kao mali tekst fajl, deljenje preko Razgovora | `ARENA22 UCITAJ`; BASIC isto | 1.1 | 1,5 č-m |

Ukupno **13,5 č-m**: 1.0 = 10, 1.1 = 1,5, 1.2 = 2. Redosled: prvo 1644 i 1645, pa 1639 sa 1640, pa 1641 sa 1642.

## Inspirisano

Balloon Help (Apple, System 7, 1991); SCUMM linija sa imenom predmeta (LucasArts, 1987); Xbox 360 dostignuća i gamerscore (Microsoft, 2005); PlayStation trofeji sa bronzom, srebrom, zlatom i platinom (Sony, PS3, 2008); Steam dostignuća i izlog na profilu (Valve, 2007 i kasnije); RetroAchievements (zajednica, PC emulatori, 2012); Game Center (Apple, iOS, 2010); Activision zakrpe za rekorde (Atari 2600, rane 1980-e, *treba proveriti*); Trex Warrior: 22nd Century Gladiator (Thalion, Amiga i Atari ST, 1991). **Primeri upozorenja, ne kopiramo:** dnevni nizovi koji teraju na osećaj krivice, kutije sa iznenađenjem i plaćena otključavanja.
