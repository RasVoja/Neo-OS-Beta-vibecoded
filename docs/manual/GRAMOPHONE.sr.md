# Hi Fi Sound Box (ranije Gramofon): priručnik

[English](GRAMOPHONE.md)

*Od 30. decembra 2026 program se zove **Hi Fi Sound Box** (izbor vlasnika); deo za snimanje, kad dođe, zove se **Sonic Catcher**. `SOUNDBOX` ga otvara; `GRAMOFON` i `GRAMOPHONE` i dalje rade. Gramofon ostaje kao koža izgleda Roots; ostali izgledi dobijaju Hi-Fi liniju. Tasteri O (fascikla) i V (vizualizer) su novi.*

Gramofon je Neo program za muziku. Njegov prvi režim, Disk, je CD plejer na stolu: disk koji se vrti, spisak pesama i velika dugmad. Lako na vrhu: stavi muziku u fasciklu, otvori Gramofon, pritisni Enter. Snaga ispod: svaki WAV se meša u brzinu zvučne karte, mesto se pamti u običnom podešavanju, a kože prate izglede.

U Neo DOS-u isto poglavlje je `PRIRUCNIK GRAMOFON`. Lekcija je `UCI GRAMOFON`, a kratka pomoć je F1 u prozoru ili `HELP GRAMOPHONE`.

## Vodič za korisnika

| Zadatak | Kako |
| --- | --- |
| Otvori Gramofon | Neo meni › Programi › Gramofon › *Gramofon · Disk (prozor)*, ili `GRAMOFON [<fascikla>]`. Bez fascikle uzima fasciklu gde si stao, inače `DH0:Music/` |
| Nabavi muziku | Stavi WAV fajlove u `DH0:Music/` (ili bilo koju fasciklu, na primer na stiku: `GRAMOFON USB0:Music/`). `SAMPLES MAKE` pravi dvanaest kratkih zvukova u `DH0:samples/` za probu |
| Pusti | Gore i dole biraju pesmu, Enter je pušta. Disk se vrti i pokazuje broj pesme; traka ispod pokazuje vreme, preklopne kartice minute i sekunde, igla VU metra koliko je glasno |
| Pauza i dalje | Razmak; opet Razmak nastavlja od iste sekunde |
| Sledeća i prethodna | N i P; posle poslednje pesme disk staje |
| Kretanje kroz pesmu | Levo i desno: 5 sekundi nazad i napred |
| Stop | S |
| Miš | Klik na pesmu je bira; dugmad (P pret., Razmak, N sled., S stop, Enter pusti) pritiskaju svoj taster |
| Meni na desni klik | Desni klik na pesmu je bira i otvara meni: Pusti izabranu, Pauza ili Nastavi, Sledeća, Prethodna, Stop, 5 sekundi napred, Tasteri (F1), Priručnik (F2). Otvara ga i taster Menu ili Shift+F10; strelice i Enter biraju, Esc zatvara |
| Zatvori i vrati se | Esc pamti fasciklu, pesmu i sekund, i zatvara. Sledeći put Enter nastavlja odatle: dobro za audio knjige i duge mikseve |
| Slušaj radio | Taster R, Programi › Hi Fi Sound Box › *Radio · srpske stanice*, ili `RADIO`. Prvi put Neo pita otvoreni katalog radio-browser.info za srpske stanice. Enter pušta; ime pesme je dole i na Traci. Opet R: novi spisak |
| Nađi druge stanice | `RADIO LIST bih` (zemlja), `RADIO GENRE narodna`, `RADIO FIND beograd`; pa `RADIO PLAY 1` |
| Dodaj svoju stanicu | `RADIO ADD http://… Moja stanica`; stoji prva |
| Promeni boje | `GRAMOFON SKIN PLATINUM`, `CDTV`, `CD32`, `3DO` ili `WOOD` |

## Pregled

| Naredba ili taster | Šta radi |
| --- | --- |
| `GRAMOFON [<fascikla>]` | prozor Disk sa WAV fajlovima fascikle, po imenu |
| `GRAMOFON SKIN <ime>` | koža (look, wood, platinum, cdtv, cd32, 3do) |
| `RADIO` | radio u istom prozoru |
| `RADIO LIST [<zemlja>]`, `FIND <reč>`, `GENRE <žanr>` | nov spisak stanica, najviše 30 |
| `RADIO STATIONS`, `RADIO PLAY <broj, reči ili http://…>`, `RADIO ADD http://… <ime>` | spisak, puštanje, svoja stanica |
| R | radio; u radiju nov spisak |
| `GRAMOFON HELP` | jedan red o naredbi |
| `PRIRUCNIK GRAMOFON`, `UCI GRAMOFON`, `HELP GRAMOPHONE` | ovo poglavlje, lekcija, kratka pomoć |
| Gore, dole, Enter | biranje, puštanje |
| Razmak, N, P, S | pauza i dalje, sledeća, prethodna, stop |
| Levo, desno | 5 sekundi nazad, napred |
| F1, F2, Esc | pomoć, ovaj priručnik u prozoru, pamti mesto i zatvara |

## Ispod haube

| Deo | Šta je |
| --- | --- |
| Pesme | `.wav` fajlovi fascikle (ne oni u fasciklama ispod), po imenu, do 40; dužina iz WAV delova `fmt ` i `data` |
| Zvuk | neo-wave.library čita PCM od 8, 16, 24 ili 32 bita bilo koje brzine, mono ili stereo, i meša ga u 24 kHz mono za zvučnu kartu; po četvrt sekunde, najviše 0,6 s ispred sata, pa pauza staje odmah |
| Bez zvučne karte | Sat i dalje ide, a prozor kaže *bez zvučne karte: vreme ide, zvuka nema* |
| Mesto | `ENVARC:gramplace`, kao `fascikla\|pesma\|milisekunde`; `TYPE ENVARC:gramplace` ga pokazuje |
| Kože | Čuva ih `GRAMOFON SKIN` u `ENVARC:gramskin`; *look* uzima boje Platinum |
| Radio | MP3 preko http, sa imenima pesama koja stanice šalju (ICY); spiskovi su obični M3U fajlovi u `DH0:radio/` (`mine.m3u`, `found.m3u`); `SETENV SAVE radioserver <ime>` uzima drugi katalog. Neo katalogu šalje zemlju ili reč koju tražiš, ništa drugo. https i AAC stanice odbija i kaže zašto; ništa se ne snima |
| Još ne | FLAC, Ogg i pravi CD uređaj (dolaze sa Linux kutijom i drajverom za diskove), https i AAC radio, sobe za produkciju |

Ugledano na: 3DO CD Player (The 3DO Company, 1993), CDTV plejer (Commodore, 1991), CD32 plejer (Commodore, 1993), Winamp (Nullsoft, 1997).
