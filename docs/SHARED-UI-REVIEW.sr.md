# Pregled zajedničkog UI-ja: lakši izbor, manje gužve, jedan način rada

[English](SHARED-UI-REVIEW.md) · **Srpski** · 1. januar 2027.

**Stanje: nacrt za odluku vlasnika.** Ništa ovde nije kodirano i ništa još nije upisano u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md). Predlozi nose oznake Z1 do Z18; brojevi koraka dodeljuju se tek kad ih vlasnik usvoji (sledeći slobodan korak na main-u danas je 1784). Svaki broj čovek-meseci (č-m, 1 č-m = 160 sati) je **procena**.

Vlasnik je tražio (1. januar 2027): *„Prođi još jednom OS shared features, menije, opcije i predloži optimizacije za lakše korišćenje, odabir opcija, racionalizaciju prostora, koju treba pretvoriti u olakšani a poboljšani zajednički UI, optimizaciju načina na koji OS radi, jasnoću interakcija sa korisnikom i njegovog inputa. Daj savremene sugestije a da se zadrži naš zen.“*

**Šta ova strana dodaje.** Raniji pregledi su već spojili mnogo toga: lestvicu tišine (1484), jedan Povratak (1485), jednu lestvicu nivoa (1730), jedno polje iza Win tastera (1731), spisak radnji (1732), školjku programa (1753), UX pregled radnog stola (1700 do 1713) i *Neo u pozadini* (1714 do 1725). Ova strana ih ne ponavlja. Čita **današnji kod** pored tih koraka i nalazi šta je i dalje razdvojeno: opcije, kontrole, kucanje, prostor i rad u mirovanju.

**Zen provera** za svaki predlog (moto iz BACKGROUND-ASSIST): ***Radi tiho, pita pre, kaže zašto.*** Uz dva pravila vlasnika: *lako na vrhu, snaga ispod* i opšti GUI princip (prekidač, 2 ili 3 dugmeta, padajuća lista, klizač).

## 1. Kratak odgovor

| # | Nalaz (provereno u kodu na main-u, 5040c56) | Šta korisnik oseti | Predlog |
| --- | --- | --- | --- |
| 1 | **Jedna opcija, mnogo kuća, različite komande.** *Efekti* su red u Neo meniju (skače na sledeći profil), pločica u Brzom panelu (`quick effects`) i izbor od tri dugmeta u Podešavanjima › Izgled (`setenv save effects calm`). Isto važi za jezik i izgled | ista stvar se ponaša na tri načina; pomoć mora da objasni svaki | **Z1 Registar opcija**: svaka opcija se definiše jednom, svako mesto se crta iz nje |
| 2 | **Dva mehanizma kontrola.** Prozor Podešavanja na radnom stolu crta svoje kontrole (tabela `Ctl` u `user/display`, 145 kontrola: 38 prekidača, 30 izbora, 23 padajuće liste, 16 klizača, 38 redova *Otvori*); programi koriste `neo-ui.library` (12 klasa). Dva izgleda prekidača, dva načina rada sa tastaturom | sitne razlike svuda, dupli posao za svaku popravku | **Z2 Jedan mehanizam kontrola** |
| 3 | **Slepo kruženje.** *Sledeći izgled*, *Jezik* i *Efekti* u menijima i Brzom panelu idu na sledeću vrednost a ne pokazuju šta dolazi | korisnik klikće dok ne izgleda kako treba, pa ne može nazad za jedan | **Z3 Biraj, ne kruži** |
| 4 | **Brzi panel ima 18 pločica**, od toga četiri za izlaz zvuka (HDMI, zvučnici, slušalice, Bluetooth), a *Ne uznemiravaj* i *Tišina* su i dalje dve pločice (lestvica tišine 1484 je planirana, nije kodirana) | panel za jedan pogled traži čitanje | **Z7 Brzi panel na dijeti** |
| 5 | **Nema zajedničkog polja za tekst.** `neo-ui.library` nema klasu za unos: tekst se menja samo u ćeliji liste, bajt po bajt, bez kursora koji se pomera, izbora, lepljenja i poništavanja, a `;` i `\|` nestaju bez reči. Najmanje deset mesta (Neo DOS, Pero, Fioka, zaključan ekran, birač boja, tastatura na ekranu, testerski sto i druga) obrađuje kucanje na svoj način (procena iz pretrage koda) | kucanje je drugačije u svakom prozoru; pogrešno slovo nestane a ne kaže se zašto | **Z8 Jedno polje, unos bez kazne**, **Z9 Srpska polja za podatke** |
| 6 | **Planirana su četiri komandna polja i četiri spiska recepata.** Komandna polja: polje Uradi… (1416), polje iza Win tastera (1731), Alt+Q u školjki (1746, 1753), pretraga menija (1720). Recepti i prvi poslovi: *Šta danas radiš?* (1582), *Gotovi poslovi* (1717), *Prvih 10 minuta* (1735), početni ekrani sa receptima (1747, 1756). Pregledi: 1229, 1231, 1419, 1710, 1744 | pre nego što se naprave, još jedna podela koju bi kasnije trebalo spajati | **Z11 Jedno polje, dva opsega**, **Z12 Jedan format recepta**, **Z13 Jedna traka Probaj** |
| 7 | **Prostor i rad u mirovanju nemaju budžet.** Brzina ima budžet (1726), ali ništa ne ograničava koliko ekrana uzima sam sistem, ni koliko često se sistem budi kad ga niko ne dira | mali ekran se napuni trakama; ventilator laptopa radi a ništa se ne dešava | **Z5 Budžet okvira**, **Z6 Jedna gustina**, **Z15 Miran kad ti miruješ** |

## 2. Šta smo pogledali

| Površina | Danas u kodu | Planirani koraci koji je diraju |
| --- | --- | --- |
| Neo meni | 13 redova (`MENU_ITEMS`), Efekti prvi, više redova kruži | 1702 jedan Neo meni, 1704 redovi kažu stanje |
| Traka menija | 5 menija, 23 grupe (`MBAR`, `MGROUPS`), omiljeno, *Više opcija…* | 1375 do 1377, 1713, 1720 |
| Brzi panel | 18 pločica (`QUICK_ITEMS`), svaka sa svojom komandom `quick …` | 991, 1484 |
| Prozor Podešavanja | 9 čvorišta, 145 kontrola (`PREFS_HUBS`, `HUB_CTLS`), svaka kuca Neo DOS komandu | 789, 992 zupčanik, 1709, 1710 |
| Meniji na desni klik | 4 odvojene tabele na stolu (sto, prozor, sat, Merač) i `neo_gfx::ctxmenu` u programima | 1412 |
| `neo-ui.library` | 12 klasa (grupa, tekst, dugme, klizač, kvačica, lista, kartice, lampica, link, o programu, proces, birač boja), nema polja za tekst | 1732, 1753, 1754 |
| Kucanje | sopstveno uređivanje reda na najmanje deset mesta | 1228 pretraga koja prašta, 1716 prepoznavanje podataka |
| Čekanje i napredak | planiran jedan prikaz napretka (1226) | 1726 do 1728 |

**Dobra vest:** tabela `Ctl` već prati opšti GUI princip (prekidač, izbor, padajuća lista, klizač), i svaka kontrola već kuca Neo DOS komandu. To je prava osnova; Z1 je samo čini jedinim izvorom.

## 3. Predlozi

Svaki red: šta je, kako prolazi Zen proveru, uzor (izvor, platforma, godina), verzija i veličina.

### 3.1 Lakši izbor

| Oznaka | Predlog | Zen: tiho · pita pre · kaže zašto | Inspired by | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| **Z1** | **Registar opcija**: svaka opcija je jedan unos u tekst fajlu po programu u `SYS:Options/`: ime (SR latinica, SR ćirilica, EN), vrsta (uključeno/isključeno, 2 do 3 izbora, lista, broj sa jedinicom), podrazumevana vrednost, jedna Neo DOS komanda i jedna Neo BASIC reč, nivo (Jednostavno, Obično, Stručno iz 1730), grupa u kojoj živi, jedan red *šta radi*, jedan red *zašto je ovo podrazumevano*, da li može da se proba, da li traži restart. Podešavanja, zupčanik (992), *Više opcija…* (1377), Brzi panel, pretraga iza Win tastera, `PREFS`, `ENVARC:` i strane pomoći **crtaju se iz njega**; vrsta kontrole sledi iz vrste opcije (GUI princip je automatski). CI provera pada za opciju definisanu van registra, za dve komande za istu vrednost ili za opciju bez reda *zašto* | bez novog prozora; opcija se nikad ne menja sama; *zašto* je deo podataka | MUI podešavanja po programu (Stefan Stuntz, Amiga, 1993); GSettings šeme (GNOME, Linux, 2010); `about:config` (Mozilla, 2004) | 1.0 | 2 č-m |
| **Z2** | **Jedan mehanizam kontrola**: prozor Podešavanja, Brzi panel i meniji na desni klik na stolu prelaze na klase `neo-ui.library` (sa vrstama opcija iz Z1); jedan prekidač, jedan klizač, jedna lista, jedan okvir fokusa, jedan balon (1711) za svaki prozor | jedan izgled, jedno ponašanje | BOOPSI (Commodore, AmigaOS 2.0, 1990) | 1.0 | 1,5 č-m |
| **Z3** | **Biraj, ne kruži**: klik na *Izgled*, *Jezik* ili *Efekti* u meniju ili Brzom panelu otvara malu listu svih vrednosti sa označenom trenutnom i živim pregledom kad se pokaže (1229); kruženje ostaje samo na tasteru (Win+L za izgled), i tada kratka poruka kaže šta je postalo i nudi *Povratak* | pokaže pre nego što promeni; kaže gde si | iskačući delovi Kontrolnog centra (Apple, macOS 11, 2020); MagicMenu (Amiga, 1993) | 1.0 | 0,5 č-m |
| **Z4** | **Opcija se sama objašnjava**: ispod svakog reda u Podešavanjima siv red *šta radi*; malo *i* otvara *zašto je ovo podrazumevano*; tačka označava vrednost koju je korisnik promenio; filter *Samo ono što sam promenio* pokazuje sve promene u odnosu na podrazumevano u jednom spisku, sa *Podrazumevano* po redu i *Sačuvaj kao recept* (tekst fajl koji se nosi na drugi PC ili profil) | kaže zašto; ništa skriveno; jedan klik nazad | filter *Izmenjeno* (KDE System Settings, 2020); ideja `PREFS DIFF` iz verzija ENV: (Neo, 2026) | 1.0 | 0,75 č-m |

### 3.2 Manje gužve, više mesta za posao

| Oznaka | Predlog | Zen | Inspired by | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| **Z5** | **Budžet okvira**: delovi samog sistema (Traka, traka menija, naslov prozora, trake alata, statusna traka) zauzimaju najviše **7 % visine ekrana na 1920x1080** u gustini Obično i 10 % u Prozračno; uvećan prozor spušta svoj naslov u traku menija gore (jedan red, ne dva); trake alata koje ne staju idu u dugme *»* umesto u drugi red; bočni paneli se skupljaju u šinu ikona i svaki program to pamti. Meri se u testu pokretanja sa snimka ekrana, javlja se kao budžet brzine (1726) | posao dobija mesto; ne prikazuje se ono što se ne koristi | uvećani prozori u gornjoj traci (Ubuntu Unity, 2011); kartice Chrome-a u naslovu (Google, 2008); meniji za višak (Android, 2012) | 1.0 | 1 č-m |
| **Z6** | **Jedna gustina**: *Zbijeno*, *Obično*, *Prozračno* za ceo sistem, jedna vrednost (gustina školjke iz 1753 postaje ova vrednost); Prozračno samo od sebe u režimu dodira i od položaja 3 klizača *Lakše za čitanje* (1224); Zbijeno se predloži jednom za Stručno na ekranima od 27" i više | jedna vrednost umesto jedne po programu; pita jednom | podešavanje gustine (Gmail, 2011); zbijeni režim (Firefox, 2019, kao pouka: zadrži ga, ne sakrivaj) | 1.0 | 0,75 č-m |
| **Z7** | **Brzi panel na dijeti**: devet pločica na vidiku (Wi-Fi, Bluetooth, zvuk sa *Ide na: ▾*, klizač lestvice tišine iz 1484, ćirilica/latinica, izgled, *Krupno, kontrastno*, energija, privatnost), ostale pod *Još*; četiri pločice za izlaz zvuka postaju jedna padajuća lista; korisnik kači i ređa pločice | jedan pogled, ne čitanje | statusna kartica Puma Phone-a (Sagem i Puma, 2010); uređivanje brzih podešavanja (Google, Android, 2014) | 1.0 | 0,5 č-m (uz 991 i 1484) |

### 3.3 Jedan zajednički UI: jasne interakcije i unos

| Oznaka | Predlog | Zen | Inspired by | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| **Z8** | **Jedno polje za unos, unos bez kazne**: klasa `field` u `neo-ui.library` koju koristi svaki prozor: pun UTF-8 u oba pisma, kursor koji ide po slovu i po reči, izbor, iseci, kopiraj, nalepi, poništi i ponovi u polju; znak koji nije dozvoljen **nikad ne nestaje bez reči**: polje u jednom redu ispod kaže zašto (*Ime ne može da sadrži \| — koristi -*); kod greške tekst ostaje a pogrešan deo je podvučen, uz primer ispravnog oblika; polje koje čita broj ili datum pokazuje kako ga je razumelo (*= petak, 8. januar 2027.*); u polju za lozinku kaže se da je uključen Caps Lock ili drugo pismo; lepljenje uklanja nevidljive znakove. Deset sopstvenih uređivača reda prelazi na nju | objašnjava umesto da odbija; čuva otkucano | string gadget sa baferom za poništavanje (Commodore, AmigaOS 1.0, 1985); NSTextField sa formaterima (NeXT, 1989); provera u polju (istraživanje Luke Wroblewskog, 2009) | 1.0 | 2 č-m |
| **Z9** | **Srpska polja za podatke**: gotove vrste polja nad Z8, sa istim čitačima kao prepoznavanje podataka iz 1716: datum (*1. 2.*, *sutra*, *petak*, *31. 12. 2026.*), iznos u dinarima i evrima (primaju se i *1.250,50* i *1250.5*), račun 3-13-2 sa kontrolnim brojem, poziv na broj, PIB i matični broj firme sa kontrolnom cifrom, JMBG sa proverom datuma (prikazan skriveno), telefon +381, poštanski broj; koriste ih obrasci u Peru, Tablica, Rokovnik, Ključar, Kofer i Instaler | uhvati grešku pre nego što košta; broj nikad ne napušta računar | provere ličnih brojeva u GOV.UK Design System (vlada UK, 2015); obrasci eUprave (Srbija, kao pouka) | 1.0 | 0,75 č-m |
| **Z10** | **Gramatika klika**: pisani spisak i CI provera za svaki Neo prozor: Enter radi glavnu radnju, Esc uvek odustaje ili zatvara; glavno dugme kaže glagol (*Sačuvaj*, *Pošalji*), nikad *OK*, i stoji uvek na istom mestu; dugme koje briše nikad nije podrazumevano i posle pokazuje *Povratak*, umesto *Da li ste sigurni?* (1417); svako prevlačenje ispod pokazivača kaže šta će se desiti (*Kopiraj na USB · Ctrl premešta*); dugo držanje je desni klik; dupli klik nikad nije jedini način; kucanje u bilo kojoj listi skače na red, bez obzira na č/c i na pismo; okvir fokusa se vidi čim se pritisne taster | predvidivo; kaže šta će se desiti | Apple Human Interface Guidelines (Apple, 1987); Amiga User Interface Style Guide (Commodore, 1991) | 1.0 | 1 č-m |
| **Z11** | **Jedno komandno polje, dva opsega**: polje Uradi… (1416), polje iza Win tastera (1731), Alt+Q u programima (1746, 1753) i pretraga menija (1720) su jedna komponenta; Alt+Q je otvara ograničenu na prednji program (*U Peru*), a *Svuda* je jednu strelicu niže; jedna istorija, jedan spisak glagola, jedan skup srpskih oblika (*napiši*, *pošalji*) | jedno mesto za učenje | paleta komandi (Sublime Text, 2011; VS Code, 2015); KRunner (KDE, 2008) | 1.0 | 0,5 č-m spajanja (štedi tri gradnje) |
| **Z12** | **Jedan format recepta**: *Gotovi poslovi* (1717), *Šta danas radiš?* (1582), *Prvih 10 minuta* (1735) i početni ekrani programa (1747, 1756) čitaju iste male fajlove recepata iz `neo-guide.library`: naslov, koraci kao radnje iz spiska (1732), vežbovna kopija ili pravi fajl; nastavnik ili roditelj napiše jedan fajl i on se vidi na sva četiri mesta | jedan format, napisan jednom | galerija Prečica (Apple, iOS 12, 2018); Amiga Installer skripte (Commodore, 1993) | 1.0 | 0,5 č-m spajanja |
| **Z13** | **Jedna traka Probaj**: svaki pregled (1229 izgledi, 1231 veće promene, 1419 probaj pre klika, 1710 redovi Podešavanja, 1744 efekti) završava se istom trakom *Zadrži · Povratak* sa istim tasterima (Enter zadržava, Esc vraća) i istim pravilom odbrojavanja | isto obećanje svuda: možeš prvo da pogledaš | *Keep these display settings?* (Microsoft, Windows, za proveru); *Test* u ScreenMode (Commodore, AmigaOS 2.0, 1990) | 1.0 | 0,25 č-m spajanja |
| **Z14** | **Listovi i bez otetog fokusa**: pitanje koje pripada jednom prozoru izlazi iz njegovog naslova kao list i blokira samo taj prozor; prozor koji se otvori dok korisnik kuca ne uzima tastaturu, nego mu dugme na Traci zasvetli; samo radnja samog korisnika dovodi prozor napred | nikad ne prekida kucanje; pita na pravom mestu | listovi (Apple, Mac OS X 10.0, 2001); sprečavanje otimanja fokusa (KDE, KWin, 2003) | 1.0 | 0,75 č-m |

### 3.4 Kako sistem radi

| Oznaka | Predlog | Zen | Inspired by | Verzija | Oko |
| --- | --- | --- | --- | --- | --- |
| **Z15** | **Miran kad ti miruješ**: budžet za radni sto u mirovanju pored budžeta brzine (1726): nema crtanja kad se ništa ne menja (crtaju se samo izmenjeni delovi), najviše 20 buđenja u sekundi (sat, treptanje kursora i pločice otkucavaju zajedno jednom u sekundi), nema upisa na disk minut (upisi u `ENVARC:` skupljaju se 1 s), nula bajtova na mrežu bez „da“; meri se u QEMU na svakom PR-u, promena preko budžeta pada; `IDLE REPORT` i Merač › *U mirovanju* pokazuju ko je probudio računar | tiho u doslovnom smislu; kaže ko ga je probudio | PowerTOP (Intel, Linux, 2007); spajanje tajmera (Apple, OS X 10.9, 2013); Amiga Wait() na signalima umesto proveravanja u krug (Commodore, 1985) | 1.0 | 1,5 č-m |
| **Z16** | **Start u slojevima**: radni sto je upotrebljiv prvi; servisi koji nisu odmah potrebni (Bluetooth, štampanje, mrežni diskovi, Linux kutija, indeksiranje) kreću kad se prvi put zatraže, ili u mirovanju (1722); `BOOTLOG` pokazuje slojeve; korisnik može servis da označi *pri startu* | sto je tu ranije; ništa ne radi bez razloga | launchd na zahtev (Apple, OS X 10.4, 2005); systemd aktivacija preko soketa (Linux, 2010) | 1.0 | 1 č-m |
| **Z17** | **Jedna keš memorija sa budžetom**: sličice, pregledi, keš fontova i ikona, keš Putnika i paketi Linux kutije žive pod jednim imenom `CACHE:` sa jednom granicom veličine, prikazani u Domaru (*Keš: 1,2 GB od 4 GB*), čiste se u mirovanju, nikad ne drže korisnikove fajlove | disk se ne puni sam; jedno mesto za pogled | `~/.cache` (freedesktop.org XDG, 2003); Storage Sense (Microsoft, Windows 10, 2017) | 1.1 | 0,75 č-m |
| **Z18** | **Danju svetlo, noću tamno**: izgled koji ima tamno lice (Jednostavno 1118, Opsidijan, Noćni neon, visok kontrast 1501) prati izlazak i zalazak sunca za izabrano mesto (podrazumevano Beograd, iz vremenske zone, bez servisa za lokaciju); prve večeri Neo **pita jednom** da li to želiš; noćno svetlo (E30) ide po istom rasporedu | pita pre; lokacija se nigde ne šalje | tamni režim *Auto* (Apple, macOS 10.15, 2019); Redshift (Jon Lund Steffensen, Linux, 2008) | 1.1 | 1 č-m |

**Zbir (procena):** ukupno 17 č-m; **1.0: 15,25 č-m** (Z1 do Z16), **1.1: 1,75 č-m** (Z17, Z18). Oko 1,5 č-m od toga je posao spajanja koji štedi gradnju tri komandna polja, četiri spiska recepata i pet traka za pregled odvojeno (Z11 do Z13), pa je pravi rast 1.0 bliži 14 č-m (oko 0,25 %).

## 4. Krajnji korisnik i prilagođavanje

| Oznaka | Krajnji korisnik | Prilagođavanje |
| --- | --- | --- |
| Z1 | svaka opcija izgleda i radi isto gde god da se nađe | sopstveni recepti podešavanja, opcije po profilu, `PREFS` skripte |
| Z2 | jedan prekidač, jedan klizač, jedan okvir fokusa u svakom prozoru | izgled kontrola iz izgleda sistema (Theme SDK) |
| Z3 | vidi sve izglede i jezike odjednom, bira jedan | kruženje na tasteru ostaje, pregled uključen ili ne |
| Z4 | zna šta podešavanje radi i zašto je tako | *Samo ono što sam promenio*, podešavanja kao recept za nošenje |
| Z5 | više mesta za pismo, fotografiju, film | budžet po programu (Stručno), naslov u gornjoj traci da ili ne |
| Z6 | ekran po meri očiju i prstiju | gustina po programu, Zbijeno za velike ekrane |
| Z7 | devet stvari za svaki dan, na jedan pogled | kačenje, redosled, sakrivanje pločica |
| Z8 | kucanje radi isto svuda i nikad ne gubi tekst | istorija polja da ili ne, čišćenje pri lepljenju da ili ne |
| Z9 | pogrešna cifra u računu ili JMBG-u uhvati se odmah | sopstvene vrste polja u Neo BASIC-u (`FIELD "pib"`) |
| Z10 | Enter i Esc uvek znače isto | redosled dugmadi SR/EN (Stručno), saveti pri prevlačenju da ili ne |
| Z11 | jedno polje za *nađi* i *uradi* | sopstveni glagoli, gde se traži |
| Z12 | gotovi poslovi iz stvarnog života | sopstveni recepti (nastavnik, roditelj, kancelarija) |
| Z13 | uvek može prvo da pogleda | dužina odbrojavanja |
| Z14 | prozor nikad ne iskoči usred rečenice | koji programi smeju sami da dođu napred |
| Z15 | tih ventilator i hladan laptop | sopstveni budžet, `IDLE REPORT` |
| Z16 | sto stiže ranije | koji servisi kreću odmah |
| Z17 | disk se ne puni ostacima | veličina keša, šta se čuva |
| Z18 | oči se odmaraju uveče | sopstveni sati, koji izgledi prate |

## 5. Srpski ugao

| Oznaka | Srpski ugao |
| --- | --- |
| Z1 | svaka opcija ima srpsko ime u oba pisma i *zašto* napisano prvo na srpskom, ne prevedeno |
| Z3 | lista jezika pokazuje *Srpski (latinica)*, *Српски (ћирилица)*, *English* jedno pored drugog, da niko ne mora da pogađa šta je sledeće |
| Z5 | budžet se meri i na 1366x768 i 1600x900, ekranima čestim na starijim kancelarijskim i školskim računarima u Srbiji |
| Z7 | pločica ćirilica/latinica uvek ostaje među devet |
| Z8 | polje prima ć, č, š, ž, đ i njihova ćirilična slova na bilo kom rasporedu tastature; u polju za lozinku Neo kaže *Kucaš ćirilicom* |
| Z9 | JMBG, PIB, matični broj, račun 3-13-2, poziv na broj po modelu 97, +381, dinari sa decimalnom zapetom i datumi *31. 12. 2026.* kao gotova polja; iste provere kao kod eUprave i banaka |
| Z10 | podvučena slova i glagoli po jeziku (*Sačuvaj*, *Pošalji*), da se srpski i engleski prozor ponašaju isto |
| Z11 | srpski glagoli u svim padežima i oba pisma (*napiši pismo*, *напиши писмо*) |
| Z12 | gotovi recepti iz srpskog života: zahtev opštini, kućni budžet u dinarima, pozivnica za slavu, školski raspored |
| Z15 | najviše znači na starim računarima i mašinama od 4 GB, čestim u srpskim školama |
| Z18 | izlazak i zalazak sunca za Beograd, Novi Sad, Niš i Kragujevac bez ikakvog servisa za lokaciju; pravoslavni praznici ostaju u Rokovniku |

## 6. Predloženi redosled

| Redosled | Oznake | Zašto |
| --- | --- | --- |
| 1 | Z1, Z2 | registar i jedan mehanizam kontrola pre nego što se doda još redova u Podešavanja (danas 145) |
| 2 | Z8, Z10 | jedno polje i jedna gramatika pre nego što još programa dobije školjku (1753) |
| 3 | Z11, Z12, Z13 | odlučiti spajanje pre nego što se kodiraju 1416, 1717, 1735, 1746 i 1747 |
| 4 | Z3, Z4, Z7 | brzi dobici na stolu, lako za test na WRX80 |
| 5 | Z15, Z16 | prvo meriti, pa podešavati; ide uz 1726 i 1727 |
| 6 | Z5, Z6, Z14, Z9 | uz programe školjke (Pero, Sound Box, NeoPhoto) |
| 7 | Z17, Z18 | 1.1 |

Ovaj redosled ide posle tekućeg reda kodiranja (Pero 1660 do 1668, 1683, 1686 …) i ne pomera ništa što je već dogovoreno.

## 7. Odluke za vlasnika

| # | Pitanje | Opcije | Preporuka |
| --- | --- | --- | --- |
| D1 | Usvojiti registar opcija i jedan mehanizam kontrola (Z1, Z2)? | da / samo registar / ne | **da**: svaka nova opcija tada sama prati GUI princip |
| D2 | Koliko smeju da budu veliki delovi sistema (Z5)? | 7 % na 1080p / 10 % / bez broja | **7 %**, 10 % u Prozračno |
| D3 | Brzi panel: devet pločica na vidiku i *Još* (Z7)? | devet / dvanaest / svih 18 | **devet**, korisnik kači ostale |
| D4 | Danju svetlo, noću tamno (Z18): kako počinje? | pita jednom prve večeri / isključeno dok se ne uključi / uključeno od starta | **pita jednom**, na Zen način |
