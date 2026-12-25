# NeoFilm: priručnik

[English](NEOFILM.md)

NeoFilm je program za video: mala montažna soba na radnom stolu. Lako na vrhu: klipovi u nizu, rez, naslov i muzika, izvoz. Snaga ispod: projekat je tekstualni fajl, a izvoz je MLT XML koji otvaraju Shotcut i `melt`.

U Neo DOS-u isto poglavlje je `PRIRUCNIK FILM`. Lekcija je `UCI FILM`, a kratka pomoć je F1 u prozoru ili `HELP FILM`.

## Vodič

| Zadatak | Kako |
| --- | --- |
| Otvori NeoFilm | Neo meni › Programi › Slike i znanje › NeoFilm, ili `FILM [<ime>]` (projekat je `DH0:Videos/<ime>.neofilm`, `film` kad nema imena) |
| Dođi do klipova | Video (MP4, MOV, MKV, WebM, AVI) stavi u `DH0:Videos/`, muziku (WAV) u `DH0:Music/`. Naslove pravi sa `VIDEO TITLE SLAVA <tekst>` (idu u `DH0:Videos/titles/`) |
| Stavi klip na traku | Izaberi ga levo strelicama, pritisni Enter. Video ide na V, muzika na A, naslov na T, tamo gde je glava (četiri sekunde) |
| Kreći se po traci | Tab, pa leva i desna strelica (sekunda; sa Shift deset), Home, End; gore i dole biraju traku |
| Seci | S seče klip pod glavom na dva dela; Del izbacuje deo i praznina se zatvara |
| Poništi | Ctrl+U poništava, Ctrl+R vraća (nema tastera na Z ni Y) |
| Pusti | Razmak pomera glavu u stvarnom vremenu; prikaz pokazuje klip i naslov |
| Sačuvaj i izvezi | Ctrl+S čuva projekat. Ctrl+E piše i `<ime>.mlt` za Shotcut i `melt`, a naslove spaja u `<ime>.ass`. Esc čuva i zatvara |

## Pregled

| Komanda ili taster | Šta radi |
| --- | --- |
| `FILM [<ime>]` | prozor sa projektom `DH0:Videos/<ime>.neofilm` |
| `FILM LOOK SIMPLE ON\|OFF` | taman izgled *Montažna soba* (uključen, podrazumevano) ili boje stola (korak 1093) |
| `FILM LEVEL QUICK\|FULL` | Brzo: jedna traka videa i jedna muzike; Puno: i traka naslova |
| `PRIRUCNIK FILM`, `UCI FILM`, `HELP FILM` | ovo poglavlje, lekcija, kratka pomoć |
| Tab, strelice, Home, End | klipovi ili traka; biranje; glava |
| Enter, S, Del, Razmak | na traku, seci, izbaci, pusti |
| Ctrl+U, Ctrl+R, Ctrl+S, Ctrl+E, F1, Esc | poništi, vrati, sačuvaj, izvezi, pomoć, sačuvaj i zatvori |

## Ispod haube

| Deo | Šta je |
| --- | --- |
| Projekat | Tekst, red po delu: `V <fajl> <od ms> <do ms>`, `A <fajl> <od ms> <do ms>`, `T <fajl> <na ms> <dužina ms>` |
| Izvoz | MLT XML 7: producent po delu, liste *video* i *music*, miks te dve, i naslovi kroz filter `avfilter.subtitles` |
| Dužine | Iz fajla: MP4 i MOV kutije, MKV i WebM elementi, AVI zaglavlje, WAV delovi `fmt ` i `data` |
| Slika | Dolazi sa video motorom (korak 1097); do tada prikaz pokazuje karticu klipa, vreme i naslov |

Inspirisano: Premiere Elements, prikaz Quick (Adobe, 2004), Shotcut (Meltytech, 2011), MLT (2004), Scala MM (Amiga, 1990-ih).
