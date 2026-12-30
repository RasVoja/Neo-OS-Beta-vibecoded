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
| Napravi naslov | T, pa 1 do 6 (Slava, Venčanje, Matura, Priredba, Dnevnik 80-ih, Yugo VHS), otkucaj tekst, Tab za ćirilicu, Enter: naslov se piše u `DH0:Videos/titles/` i ide na T tamo gde je glava. U Neo DOS-u: `VIDEO TITLE <vrsta> [CIR] <tekst>` |
| Koristi miš | Klik na klip ga bira; klik na traku bira traku i stavlja glavu na to mesto; dugmad ispod prikaza (S seci, Del izbaci, Razmak pusti, T naslov, G vodič, Ctrl+E izvoz) pritiskaju svoj taster |
| Meni na desni klik | Desni klik prvo bira mesto, kao levi, pa otvara meni za njega. Na klipu u korpi: Na traku, Naslov…, Vodič…, Na vremensku liniju, Vrati, Ponovi, Sačuvaj, Izvezi, Tasteri, Priručnik, Zatvori. Na vremenskoj liniji: Seci ovde, Izbaci deo, Pusti / stani, Naslov…, Tiša muzika ispod glasa, Vrati, Sačuvaj, Izvezi, U korpu sa snimcima, Tasteri, Priručnik. Otvara ga i taster Menu ili Shift+F10 |
| Prati vodič | Pritisni G (ili `FILM LEVEL GUIDED`, pa se birač otvara sam) i izaberi 1 *Iseci dosadni deo*, 2 *Dodaj naslov* ili 3 *Muzika ispod govora*. Traka ispod prikaza kaže sledeći korak i sama ide dalje kad vremenska traka pokaže da je gotov |
| Muzika ispod govora | M stišava muziku za 12 dB dok video govori; traka A tada piše A-. Opet M vraća punu muziku |
| Sačuvaj i izvezi | Ctrl+S čuva projekat. Ctrl+E piše i `<ime>.mlt` za Shotcut i `melt`, a naslove spaja u `<ime>.ass`, i `<ime>.render.sh`, red za `melt` koji pravi MP4 na motoru ovog PC-ja. Esc čuva i zatvara |

## Pregled

| Komanda ili taster | Šta radi |
| --- | --- |
| `FILM [<ime>]` | prozor sa projektom `DH0:Videos/<ime>.neofilm` |
| `FILM LOOK SIMPLE ON\|OFF` | taman izgled *Montažna soba* (uključen, podrazumevano) ili boje stola (korak 1093) |
| `FILM LEVEL QUICK\|FULL\|GUIDED` | Brzo: jedna traka videa i jedna muzike; Puno: i traka naslova; Vođeno: Puno sa biračem vodiča (korak 1094) |
| `FILM ENGINE [AUTO\|CPU\|GPU]` | video motor sloj po sloj: dekodiranje, obrada, prikaz, kodiranje, na grafičkoj kartici (Intel oneVPL, AMD VA-API, NVIDIA NVENC) ili procesoru (FFmpeg, SVT-AV1); CPU drži sve na procesoru, AUTO i GPU koriste karticu (korak 1097) |
| `PRIRUCNIK FILM`, `UCI FILM`, `HELP FILM` | ovo poglavlje, lekcija, kratka pomoć |
| Tab, strelice, Home, End | klipovi ili traka; biranje; glava |
| Enter, S, Del, Razmak | na traku, seci, izbaci, pusti |
| G, M | birač vodiča, muzika ispod govora |
| T, miš | novi naslov na T; klip ili mesto na traci |
| Ctrl+U, Ctrl+R, Ctrl+S, Ctrl+E, F1, Esc | poništi, vrati, sačuvaj, izvezi, pomoć, sačuvaj i zatvori |

## Ispod haube

| Deo | Šta je |
| --- | --- |
| Projekat | Tekst, red po delu: `V <fajl> <od ms> <do ms>`, `A <fajl> <od ms> <do ms>`, `T <fajl> <na ms> <dužina ms>` |
| Izvoz | MLT XML 7: producent po delu, liste *video* i *music*, miks te dve, i naslovi kroz filter `avfilter.subtitles` |
| Dužine | Iz fajla: MP4 i MOV kutije, MKV i WebM elementi, AVI zaglavlje, WAV delovi `fmt ` i `data` |
| Slika | Pravi je Linux kutija (Shotcut, `melt`); prikaz pokazuje karticu klipa, vreme i naslov |
| Naslovi | ASS fajlovi (1920x1080) sa slovima, bojom i mestom vrste; Yugo VHS dodaje *PLAY ▶* u gornji levi ugao; ćirilica ide po istom pravilu latinica u ćirilicu kao CLIPS (lj, nj, dž jedno slovo), ime fajla dobija `cir-` |
| Vodič | Svaki korak je provera na traci: više delova na V posle S, manje posle Del, deo na T, deo na A, stišana muzika, pritisnut Razmak |
| Izvoz na procesoru | `<ime>.render.sh` daje melt-u `real_time=-<jezgra - 1>`: sva jezgra osim jednog, da sto nikad ne zastane; `FILM ENGINE` pokazuje jezgra i da li postoje AVX2 i AVX-512 (SVT-AV1 po njima bira svoje puteve) |
| Muzika ispod govora | Red `duck on` u projektu; u izvozu filter `volume` sa `gain` 0.25 na listi *music* |
| Motor | Bira se po grafičkoj kartici na PCI magistrali; `<ime>.render.sh` pokreće `melt <ime>.mlt -consumer avformat:<ime>.mp4 vcodec=<av1_qsv\|av1_vaapi\|av1_nvenc\|libsvtav1> acodec=libopus` |

Inspirisano: Premiere Elements, prikaz Quick (Adobe, 2004), Shotcut (Meltytech, 2011), MLT (2004), Scala MM (Amiga, 1990-ih).
