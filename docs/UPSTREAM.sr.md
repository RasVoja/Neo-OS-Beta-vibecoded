# Vraćamo slobodnom softveru: put ka upstream-u (koraci 787 i 788)

*English version: [UPSTREAM.md](UPSTREAM.md)*

Vlasnik je odlučio (16. decembar 2026): *„ubaci i u promo, i u zadatke, i upstream kao standardni feature OS-a pri dopuni FLOSS softvera“*. Zato kad god Neo Boing Platinum OS nešto dodaje slobodnom programu koji isporučuje, rad ide uvek istim redom, i korisnik to vidi u sistemu. Samo dokumentacija, ništa nije kodirano.

## Pravilo u tri koraka

| Red | Šta Neo radi | Kada | Šta ostaje u Neu |
| --- | --- | --- | --- |
| 1 | **Prvo Neo dodaci i servisi**: dodaci (plug-ins), ekstenzije, šabloni podešavanja, palete, predlošci i Neo servisi sa kojima program već razgovara (portali, D-Bus, sličice). Kod samog programa se ne dira | uvek prvo, od 1.0 | dodatak, u Neo paketu |
| 2 | **Posle toga zakrpa upstream-u**: ono što ne može kroz dodatak ide u projekat samog programa kao merge request, sa testom i opisom na engleskom | kad dodatak nije dovoljan, od 1.1 | ništa, čim upstream prihvati |
| 3 | **Fork samo ako upstream odbije**: mala javna Neo grana samo sa odbijenom izmenom, presložena (rebase) na svako novo izdanje, sa zapisanim razlogom | tek posle jasnog „ne“ | najmanja izmena, javno |

Svaka izmena ima jedan red u javnom **spisku za upstream** (`docs/upstream/LIST.md`, nastaje kad se kodira korak 787): program, izmena, vrsta (dodatak, zakrpa, fork), link, stanje (*u Neu*, *poslato*, *prihvaćeno*, *odbijeno*), datum. Zakrpa koju upstream prihvati uklanja se iz Nea sa sledećim izdanjem upstream-a.

Licence: dodaci i zakrpe nose licencu samog programa (GIMP i Inkscape GPLv3 ili novija, Kdenlive GPLv2 ili novija, MLT LGPL) i navode autore; Neo kod ostaje GPLv3.

## Opšte i automatski (vlasnik, 17. decembar 2026)

Put ka upstream-u je **opšte pravilo za svaki doprinos Neo-a bilo kom slobodnom programu**, ne odluka po programu. Važi samo od sebe: svaki korak plana koji dopunjuje, popravlja ili prevodi slobodan program dobija red u tri koraka iznad i red na spisku za upstream **bez posebne odluke**. GIMP, Inkscape, Kdenlive i Audacity su samo prvi primeri. Kad se korak kodira, njegov red za upstream je deo *gotovog*, isto kao njegovi SR i EN docs.

## Naši programi, ne čisti

Gde Neo ima svoj izmenjeni program, **Neo nudi samo svoju verziju**. Riznica, Instaler (*Šta da instaliram*), start meni i promocija ne nude čist upstream program pored njega (nema čistog GIMP-a pored NeoPhoto-a, ni čistog Audacity-ja pored Talasa). Svaki Neo program i dalje kaže na čemu je napravljen (pravilo iz APP-NAMES: uvodni ekran, O programu, Pomoć) i zahvaljuje autorima. Dok se Neo verzija ne kodira, upstream program može da radi u Linux kutiji, označen kao *privremeno*. Svako i dalje može sam da instalira bilo šta sa Flathub-a u Linux kutiju; Neo to samo ne stavlja na policu.

**Šta je novo i zašto je lakše (za isticanje u docs i promociji):**

| Neo program | Napravljen na | Šta Neo dodaje | Zašto je lakše za upotrebu |
| --- | --- | --- | --- |
| **NeoPhoto** | GIMP i Inkscape | rasterska slika i vektori u jednom programu, *Sačuvaj za Neo*, pametna popravka (841), palete tema, ispravan srpski ćirilični kurziv | jedno mesto za fotografije i crteže, bez biranja između dva programa |
| **NeoFilm** | Kdenlive i MLT | proxy fajlovi u pozadini, FFV1 master, AV1 na grafičkoj karti, Neo profili za izvoz | 4K montaža na običnom PC-ju, izvoz jednim klikom |
| **Talas** | Audacity | režim Gramofona, pregled efekta uživo, glasnoća po EBU R128, regioni u fajlove, razmena među režimima | popraviš snimak bez izlaska iz muzičkog programa |
| **Putnik** | WebKit | engine po sajtu, Štit uključen od starta, strana na ćirilici ili latinici, Mojeek bez AI, Retro prikaz (877) | mirno, privatno pregledanje bez podešavanja |
| **Gramofon** | HippoPlayer, libopenmpt, Hydrogen, projectM | Biblioteka, Disk, Produkcija i Uredi u jednom prozoru, Amiga i čip formati, skinovi tema | sav rad sa muzikom na jednom mestu |
| **Pero** | Neo-ov sopstveni program (sopstveni DOCX, ODT, RTF u 1.0); LibreOffice iza njega za teške slučajeve | režimi običan tekst, Markdown i HTML, pošalji kao mejl | pišeš i šalješ bez brige o formatu |
| **Album** | gThumb | Neo Kit interfejs, Smart Drop, uvoz sa kamere (738) | slike sređene bez podešavanja |
| **Ormar** | Haiku Tracker, libarchive | dva panela, arhive i diskovi kao fascikle, `UDF:` (869) | jedan menadžer fajlova za diskove, optičke diskove, telefone i arhive |

**Promo rečenica:** *Nije paket tuđih programa: Neo programi na slobodnom softveru, olakšani, a ono što poboljšamo vraćamo.* EN: *Not a bundle of other people's programs: Neo programs built on free software, made easier, with what we improve sent back.*

## Prva tri programa

Nema novog programa: sve živi u NeoPhoto-u, NeoFilm-u i Linux kutiji (pravilo *više u svakom programu*).

| Program u Neu | Upstream | Neo dodaci i servisi (korak 787, 1.0) | Zakrpe upstream-u (korak 788, 1.1) |
| --- | --- | --- | --- |
| **NeoPhoto** (rasterska slika) | GIMP 3 | Python dodaci: *Sačuvaj za Neo* (izvoz za pozadine stola, ikone i sličice), Neo profil boja, paleta (`.gpl`) za svaku Neo temu, Neo četkice i predlošci (A4 pismo, plakat, Dijanine nalepnice) | ono što test lista koraka 727 nađe a samo GIMP može da popravi: kuke za teme, detalji dijaloga za fajlove preko portala, srpski tekst |
| **NeoPhoto** (vektori, Inkscape deo) | Inkscape 1.x | ekstenzije (`.inx` sa Python-om): izvoz u Neo set ikona (korak 225) u svim veličinama, palete tema, predlošci, biblioteka Dijaninih simbola | isto kao gore, za Inkscape |
| **NeoFilm** | Kdenlive nad MLT-om | profili za izvoz za Neo plejer i telefone, šabloni efekata i prelaza, predlošci natpisa, LUT-ovi po temi, Neo raspored tastera sa Win tasterom, proxy podešavanja koraka 286 do 291 | popravke nađene u koracima 727 i 732, MLT popravke gde tamo pripadaju |
| **Talas** (režim Uredi u Gramofonu, dodato 17. decembra 2026, korak 867) | Audacity 3.x (GitHub, audacity/audacity) | Nyquist dodaci i makroi: predlošci glasnoće (EBU R128, RTS, striming, podkast), predlošci lanca za mastering, *Iseci kasetu u pesme*, boje Neo teme, raspored tastera sa Win tasterom; Neo dijalog za fajlove i meniji kroz servise ispod | spektralna popravka, izvoz regiona i detalji glasnoće koje dodatak ne može, uvoz i izvoz Amiga 8SVX, ispravke srpskog prevoda na ćirilici i latinici (Audacity prevodiocima) |

Servisi koje sva tri koriste bez zakrpe: Neo dijalog za fajlove preko xdg-desktop-portal-a (korak 726), meniji u Neo traci menija preko D-Bus globalnog menija (korak 725), Neo tema za GTK i Qt (korak 723), Neo sličice (korak 226).

Posle ova tri, isti put važi za **svaki slobodan program koji Neo doda ili dopuni** (gThumb za Album, Paket otvorenih igara, LibreOffice u 1.1, programi Linux kutije u koraku 750): to je standardni deo dopune FLOSS softvera u Neu, a ne jednokratna stvar.

## Gde se vidi u sistemu

| Gde | Šta |
| --- | --- |
| **Pomoć › Neo dodaci i upstream** (stavka pull-down menija u NeoPhoto-u, NeoFilm-u i Albumu) | koje Neo dodatke ovaj program ima i šta je poslato njegovim autorima |
| **Riznica (katalog otvorenih programa), kartica programa** | kartica *Neo i upstream*: dodaci, poslate zakrpe, prihvaćene zakrpe, fork ako postoji, sa linkovima |
| **Start meni › Sistem › Vraćamo zajednici** | ceo spisak za upstream, po programima |
| **Neo DOS** | `UPSTREAM` (spisak), `UPSTREAM gimp` (jedan program), `UPSTREAM STATUS` (poslato, prihvaćeno, odbijeno) |
| **O programu** u svakom programu | *Napravljeno na GIMP-u 3 (GPLv3), Neo dodataka: 6, prihvaćeno upstream: 2* i zahvalnica autorima |

## Koraci

| Korak | Šta | Verzija | Oko |
| --- | --- | --- | --- |
| **787** | **Prvo Neo dodaci i spisak za upstream**: dodaci i servisi iznad za GIMP, Inkscape i Kdenlive, javni spisak za upstream, kartica u Riznici, stavka u Pomoći, stavka u start meniju, `UPSTREAM` u Neo DOS-u i pravilo zapisano u CONTRIBUTING (dodatak, pa zakrpa, pa fork). Dolazi posle 723 do 727 | 1.0, grupa 2 | 1,5 č-m |
| **788** | **Zakrpe upstream-u kao standardni put**: ono što dodaci ne mogu ide GIMP-u (GNOME GitLab), Inkscape-u (GitLab) i KDE Invent-u (Kdenlive) kao merge request sa testovima; srpski prevodi timovima za prevod; fork samo ako odbiju, mali i javni; prihvaćene zakrpe izlaze iz Nea sa sledećim izdanjem upstream-a; isti put za svako novo izdanje upstream-a uz korak 732 i za svaki FLOSS program dodat kasnije | 1.1 | 2 č-m |

Svako novo izdanje upstream-a i dalje dobija proveru od 20 do 40 sati po programu (koraci 727 i 732); korak 788 dodaje samo vraćanje izmena.

## Naši FLOSS doprinosi, na jednom spisku (za docs i promociju)

Vlasnik je tražio (17. decembar 2026) da se doprinosi Neo-a slobodnom softveru posebno istaknu u docs i promociji. Svaki ide istim pravilom (dodatak, pa zakrpa, pa fork samo ako odbiju) i ulazi na javni spisak za upstream kad se kodira.

| Upstream projekat | Šta Neo vraća | Koraci |
| --- | --- | --- |
| GIMP | zakrpe iz NeoPhoto test liste, srpski prevodi | 787, 788, 727, 732 |
| Inkscape | isto za vektore | 787, 788 |
| Kdenlive i MLT | ispravke iz NeoFilm-a, srpski prevodi | 787, 788 |
| **Audacity** | ispravke iz Talasa (spektralna popravka, regioni, glasnoća, 8SVX), srpski prevodi | 867, 788 |
| AROS | srpski katalozi, `serbian.language`, rasporedi tastature | 810 |
| GNOME i KDE timovi za prevod | srpski na ćirilici i latinici | 788, 758 |
| Alati za diskove (libburnia, udftools, dvdisaster) | ispravke nađene pri izradi handlera `UDF:` i provere diskova | 869 |
| NetSurf | ispravke nađene u Retro prikazu Putnika | 877 |

**Promo rečenica:** *Gradimo na slobodnom softveru i vraćamo: GIMP, Inkscape, Kdenlive, Audacity, AROS i srpski prevodi.* Brojač u Pomoć › *Neo dodaci i upstream* i u README-u pokazuje poslate i prihvaćene zakrpe kad se korak 787 kodira.

## Srpski aspekt

Srpski prevodi GIMP-a, Inkscape-a i Kdenlive-a (ćirilica `sr`, latinica `sr@latin`) koje Neo proverava za korake 727 i 758 vraćaju se GNOME i KDE timovima za prevod, pa ih dobija svaki korisnik Linuksa u Srbiji, ne samo korisnici Nea. Problemi sa srpskim oblicima ćiriličnih slova (б, г, д, п, т u kurzivu) prijavljuju se projektima fontova i alata. Promo rečenica: *Neo gradi na slobodnom softveru i vraća, i na srpskom.*

## Inspirisano sa

| Izvor | Platforma | Godina |
| --- | --- | --- |
| Načelo „upstream first“ (ostani blizu upstream-a) | Fedora | 2008, za proveru |
| DEP-3 označavanje zakrpa (Forwarded, Applied-Upstream) | Debian | 2009 |
| Upstream first za izmene kernela | ChromeOS | 2010-e, za proveru |
| GIMP dodaci i Script-Fu | GIMP | 1997 |
| Inkscape ekstenzije | Inkscape | 2000-e, za proveru |
| MLT šabloni i Kdenlive profili za izvoz | KDE, MLT | 2000-e, za proveru |
| Portovi koji šalju popravke autorima | MorphOS, Haiku | 2000-e, za proveru |

## Promo

- Slogan: *Gradimo na slobodnom softveru i vraćamo.* Engleski: *Built on free software, giving back.*
- Gde: README (odeljak *Napravljeno na otvorenom kodu*), promo brošura, glasno lansiranje 1.0 (FLOSS Reddit, Hacker News, OSNews), strana *Šta donosi 1.1*. Ništa se ne objavljuje bez vlasnikovog zelenog svetla.
- Video i demo: kratka scena *Pomoć › Neo dodaci i upstream* i kartica u Riznici, renderuje se na sledećem milestone-u, SR i EN.
