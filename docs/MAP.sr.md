# Mapa: mape bez interneta, i svaka adresa je mesto

[English](MAP.md) · **Srpski** · Plan, 28. novembar 2026.

**Mapa** (EN: *Map*) je NBPOS program za mape, zasnovan na OpenStreetMap-u: mape koje rade bez interneta, rute peške, biciklom i kolima, i jedna sistemska ideja koja je vezuje za sve ostalo, **adresa napisana bilo gde je mesto koje možeš da otvoriš**. Sve ovde je **[lite]**: samo softver, na običnim x86_64 i ARM računarima, Neo hardver nije potreban.

## Šta Mapa radi [lite]

- **Mape bez interneta:** jednom preuzmeš državu ili region (Srbija je nekoliko stotina megabajta), pa pretražuješ, razgledaš i planiraš sa isključenom mrežom. Ažuriranja se nude jednom mesečno, nikad nasilno.
- **Rute:** peške, biciklom (sa prikazom uspona) i kolima, sa uputstvima skretanje po skretanje, i bez interneta. Javni prevoz gde grad objavljuje otvorene GTFS podatke, uz internet.
- **Pretraga bez naloga:** mesta, adrese i zanimljive tačke traže se na tvom računaru; ništa o tome šta gledaš ne ide nekoj firmi.
- **Obeleživači i tragovi:** sačuvana mesta i pređene staze kao obični GPX i KML fajlovi u Ormaru, pa se otvaraju u svakom drugom programu za mape.
- **Slojevi mape:** standardna, planinarska (staze i izohipse), biciklistička i velika mapa visokog kontrasta za slabiji vid.

## Svaka adresa je mesto (ideja tipova podataka)

Sistem prepoznaje adresu kao što prepoznaje sliku: preko **Datatypes** (tipova podataka). Kad Pero, Pismo, Razgovor, Putnik, Listaj, Rokovnik ili čak Neo DOS prikažu tekst koji je adresa, ime mesta ili koordinate, on je tiho podvučen. Klik ga otvara u Mapi; desni klik nudi **Prikaži na mapi**, **Ruta odavde** i **Kopiraj kao koordinate**. Radi i Pametno spuštanje: prevučeš adresu na Mapu na Traci i Mapa je prikaže. Prepoznavanje radi na tvom računaru (libpostal za adrese, obični obrasci za koordinate i plus kodove), bez interneta.

## Mapa sa drugim programima

- **Pošalji lokaciju u Razgovoru:** podeliš izabrano mesto, ili gde si sada ako računar to zna, kao malu karticu sa mapom; prijatelj je otvara u svojoj Mapi. To je jednokratan položaj, nikad praćenje uživo, osim ako ga oboje uključe na zadato vreme.
- **Rokovnik:** događaj sa mestom pokazuje malu mapu i *Kreni u 17:40* za rutu kojom obično ideš; klik otvara rutu.
- **DreamCatcher:** čvor može da nosi mesto; tabla se može prikazati kao mapa (plan izleta, terenski projekat, porodično stablo po gradovima).
- **Pismo i Pero:** adresa u pismu postaje mesto; *Umetni mapu* stavlja malu statičnu mapu u dokument ili HTML mejl, nacrtanu na tvom računaru.

## Školski režim: zborna mesta i mesta okupljanja

Sa **Školskom klupom** škola može da objavi, na svojoj mreži:
- **zborna mesta** za evakuaciju (dvorište, igralište preko puta), prikazana u Mapi svakog učenika i na školskoj strani za hitne slučajeve, bez interneta;
- **mesta okupljanja za izlet** (školska kapija u 9:00, parking kod manastira), sa rutom i vremenom, poslata razredu kao kartica Školske klupe;
- **plan same škole** gde ga škola nacrta (učionice, sala, izlazi).
Lokacija učenika se ne prikuplja; mapa pokazuje samo mesta, ne ljude.

## Inspirisano sa

| Inspirisano sa (platforma, godina) | Šta je radilo dobro | Šta Mapa uzima |
| --- | --- | --- |
| **OpenStreetMap** (veb, 2004) | Slobodna mapa sveta koju prave ljudi, pod otvorenom licencom | Sve podatke mape (ODbL), sa navođenjem na mapi |
| **Organic Maps** (Android, iOS, Linux i macOS, 2021) | Brze mape i rute bez interneta, bez praćenja i reklama | Osnovnu mašinu i format mapa bez interneta, prvo u Linux kutiji (Apache-2.0) |
| **OsmAnd** (Android, iOS, 2010) | Bogati slojevi bez interneta: planinarenje, izohipse, biciklizam | Planinarski i biciklistički sloj, GPX tragove |
| **Amiga tipovi podataka** (AmigaOS 3.0, 1992) | Sistem zna tip, svaki program ga koristi | Adresa je tip podataka; svaki program može da je otvori u Mapi |
| **Apple data detectors** (Mac OS X 10.5, 2007) | Adrese i datumi u tekstu postaju klikabilni | Isto u svakom NBPOS programu, bez interneta, bez naloga |

## Demo i video

Zajedno sa zadacima i temperaturom: `docs/html/sr/demo/neo-zadaci-mapa.html` (kartica *Mapa*) i video `docs/video/sr/NBPOS-zadaci-mapa-sr.mp4`; EN: `neo-tasks-map.html`, `NBPOS-tasks-map-en.mp4`.

## Koraci kodiranja i procena

Posle koraka 209 ([TASKS.sr.md](TASKS.sr.md)):

| Korak | Posao |
| --- | --- |
| 210 | Mapa u Linux kutiji: desktop mašina Organic Maps-a sa Neo temom, preuzimanje i ažuriranje mapa bez interneta |
| 211 | Rute (peške, biciklom, kolima), pretraga, obeleživači i tragovi kao GPX i KML fajlovi |
| 212 | Tip podataka adresa: prepoznavanje u Neo Kit tekstu, Prikaži na mapi, Ruta odavde, Pametno spuštanje na Mapu |
| 213 | Pošalji lokaciju u Razgovoru, mesta u Rokovniku i DreamCatcher-u, Umetni mapu u Peru i Pismu |
| 214 | Školski režim: zborna mesta, mesta okupljanja za izlet i plan škole preko Školske klupe |

Oko **10 čovek-meseci**: mašina u Linux kutiji i Neo tema 3, rute, pretraga i fajlovi 2, tip podataka adresa 2, veze sa drugim programima 2, školski režim 1. Kasnije Neo Kit interfejs za Mapu zamenjuje Qt interfejs. Licence: podaci OpenStreetMap-a ODbL (navođenje se prikazuje), Organic Maps Apache-2.0, libpostal MIT; OsmAnd (GPL-3.0) samo kao izvor ideja.

Vidi i [FEATURES.sr.md](FEATURES.sr.md), [UNIQUE-FEATURES.sr.md](UNIQUE-FEATURES.sr.md) (stavka 19), [WRITE-SEND-TALK.sr.md](WRITE-SEND-TALK.sr.md), [DREAMCATCHER.sr.md](DREAMCATCHER.sr.md), [EVERYDAY-APPS.sr.md](EVERYDAY-APPS.sr.md).
