# Srpska provera radnog stola, menija i Neo DOS-a (korak 758)

Vlasnik je tražio (12. decembar 2026) proveru svake srpske reči u programima i u Neo DOS-u: pogrešne ili besmislene fraze, stavke menija i prečice koje ne kažu pravu radnju, i engleski ostavljen u srpskom. Pročitano je oko 805 srpsko-engleskih parova u `user/` i svaka poruka Neo DOS-a bez srpske verzije. Engleska verzija: [TRANSLATION-REVIEW.md](TRANSLATION-REVIEW.md).

## Ispravljeno

| Gde | Bilo | Sada | Zašto |
| --- | --- | --- | --- |
| Traka menija, meni *View* | Izgled | **Prikaz** | *Izgled* je ime stavke u istom meniju (Izgled › Izgled); *Prikaz* je uobičajena srpska reč za View, a docs je već koriste |
| Meni Prikaz, tema Pomoći | Ekran i karta | **Ekran i grafička kartica** | *karta* je mapa ili karta za prevoz; grafička kartica je *grafička kartica* |
| Tema Pomoći *Ekran i kartica* | GFX pokazuje kartu i monitor | GFX pokazuje **grafičku karticu** i monitor | isto |
| Pitanje RESET (Restart, Laku noć, Odustani) | Ponovo | **Restartuj** | samo *Ponovo* znači *opet* i ne kaže šta se dešava |
| Dugmad Kosača i njegova tema Pomoći | Ponovo | **Restartuj** | isto |
| Meni desnog klika na prozor | Napred | **U prvi plan** | *Napred* se čita kao *napred* ili *sledeće*; radnja dovodi prozor u prvi plan |
| Domar, dugme zaustavljenog zadatka | Dalje | **Kreni** | *Dalje* znači *sledeće*; dugme nastavlja zadatak |
| KIT GADGETS | Pita, Stubići | **Kružni grafikon, Stubičasti grafikon** | *pita* je jelo; ovo su imena grafikona |
| KEYS FROM MAC, Command+Q | zatvori kućicu (X) | zatvori **prozor** (X) | radnja zatvara prozor |
| KIT LIST | Drugi klik okreće red | Drugi klik **obrće redosled** | *red* je i vrsta u tabeli; obrće se redosled |
| Neo DOS, oko 35 poruka samo na engleskom | npr. *Deleted*, *Renamed*, *The Bin is empty.*, *Look:*, EDIT, CMP, GRAB, ENVARC:, RAM:, Restart, NOTIFY, TOUR | na srpskom (latinica i ćirilica) kad je `lang` `sr` ili `cyr`; engleski ostaje reč po reč | engleski u srpskom |
| Red pri prvom startu | samo engleski | i srpski | isto |

## Odlučio vlasnik (30. decembar 2026)

| # | Gde | Odluka | Urađeno u kodu |
| --- | --- | --- | --- |
| 1 | Neo meni, pitanje RESET | *Laku noć* ostaje | ništa ne treba menjati |
| 2 | Shift+Alt+Alt | **topli restart**: restartuje Neo bez BIOS-a (korak 616), pa nije reset do BIOS-a | obilazak, HELP, savet u Kitu, boot test (EN *warm restart*) |
| 3 | Obilazak | **Obilazak** svuda (*tura*, *tutorijal* samo kao reči za pretragu) | Neo meni, naslov prozora, red u Pomoći, Dijana, TOUR redovi u Neo DOS-u, red u Prefs |
| 4 | Čuvanje | **Sačuvaj** svuda umesto *snimi* kad se čuva (snimanje zvuka i ekrana ostaje *snimi*) | *Sačuvaj na DH0:*, *Sačuvano*, *nije sačuvan*, `RESTART (sačuvaj stanje…)`, `SACUVAJ` pored `SNIMI` u STATE i TALAS |
| 5 | GFX PROFILE | **nedostupno**, a kad se pređe mišem, Dijana kaže šta fali da bi se koristilo | reč u Neo DOS-u; prelaz mišem je novi korak **1442** |
| 6 | TOUCH | **Dodirnuto:** (to je radnja) | Neo DOS |
| 7 | Dijanin lavež | **Vau!** i **Av!** na smenu | radni sto, klik na Dijanu |
| 8 | INSTALL CHECK | **Neo nije u spisku firmvera.** | Neo DOS |
| 9 | Vremeplov | *Povratna karta* ostaje | ništa ne treba menjati |

## Za vlasnika da odluči (odgovoreno 30. decembra 2026, vidi gore)

| # | Gde | Sada | Pitanje |
| --- | --- | --- | --- |
| 1 | Neo meni, pitanje RESET | *Laku noć* = Shut down | Da ostane šaljivo *Laku noć*, ili *Isključi* (kao svuda)? |
| 2 | Shift+Alt+Alt | obilazak kaže *meki reset*, ACCESS KEYS kaže *topli restart* | Jedno ime za oba? (predlog: *topli restart*, kao u docs koraka 616) |
| 3 | Sam obilazak | *Prvi koraci* na stolu, *Obilazak* u Neo DOS-u, *tura* u Podešavanjima, vlasnik kaže *tutorijal* | Jedna reč? (predlog: *Prvi koraci* svuda, *tutorijal* samo kao reč za pretragu) |
| 4 | Dugme Kosača | *Sačuvaj* (EN *Save report*) | *Sačuvaj izveštaj* ne staje u dugme od 100 px; ostaje *Sačuvaj*? |
| 5 | GFX PROFILE | *sivo* za izbor koji nije dostupan | *nedostupno*, ili da ostane *sivo*? |
| 6 | TOUCH | *Datum osvežen:* (EN *Touched*) | u redu, ili *Dodirnuto*? |
| 7 | Dijanin lavež | *Vau!* | *Av!* je srpski lavež; promeniti? |
| 8 | INSTALL CHECK | *Neo nije bio u spisku firmvera.* | *nije bio* za *No Neo entry*; da bude *Neo nije u spisku firmvera.*? |
| 9 | Vremeplov | *Povratna karta* | šala ostaje, ili *zapis za vraćanje*? |

Ovih devet pitanja su test zadaci u [REAL-PC-TEST.sr.md](REAL-PC-TEST.sr.md), odeljak 4au: vlasnik ih rešava kasnije (16. decembar 2026).

## Još nije urađeno

- Oko 120 redova Neo DOS-a je i dalje samo na engleskom: redovi upotrebe komandi (`COPY <from> <to>` i slično, gde bi se menjali samo *<file>*, *<name>*), BENCH i sysbench redovi, GURU, greške jezgra (*cannot ask the kernel*), red tastera EDIT-a, *Running* u STARTUP-u. Sledeća runda može da ih uzme.
- Stare test liste (REAL-PC-TEST 4n, 4ad i druge) kažu *Izgled ›* za meni View; od sledećeg ISO-a je *Prikaz ›*.

Inspirisano: srpska lokalizacija GNOME-a i LibreOffice-a (*Prikaz* za View, *grafička kartica*).
