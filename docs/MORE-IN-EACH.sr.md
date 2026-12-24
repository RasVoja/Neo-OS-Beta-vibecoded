# Više u svakom programu, ne više programa

[English](MORE-IN-EACH.md) · **Srpski** · Plan, 28. novembar 2026.

**Pravilo** (Vojin, 28. novembar 2026): NBPOS raste tako što programi koje već ima dobijaju više posla, a ne tako što se dodaju novi programi. Ne trebaju nam dva pregledača, ali jedan pregledač može da ima dva web motora. Alatu za čišćenje ne treba posebna ikona kad Domar može da dobije karticu za to. Svaka ideja ispod prati to pravilo. Sve je **[1.0]**: samo softver, na običnim x86_64 i ARM računarima.

Zasluge navodimo što poštenije možemo; gde detalj originala još treba proveriti, red to i kaže.

| # | Program | Šta dobija | Inspirisano sa (platforma, godina) | Viđeno i u |
| --- | --- | --- | --- | --- |
| E1 | **Pregledač: dva motora, jedan program** | WPE WebKit ostaje glavni motor. Ako stranica ne radi, *Otvori ovu karticu drugim motorom* prebacuje samo tu karticu na drugi motor, a Pregledač to pamti za taj sajt. Drugi motor je Servo kad bude spreman za ugradnju; do tada Gecko prikaz iz Linux kutije. Jedan skup obeleživača, lozinki (Ključar), istorije i pravila Brave za oba | Odyssey Web Browser, WebKit na MorphOS-u (2010-te; i na AROS-u, detalj treba proveriti); Microsoft Edge *IE režim*, drugi motor po kartici (2021), i dodatak IE Tab za Firefox (2006) | Vivaldi i Brave dele jedan motor; Servo (za ugradnju, od 2023. pod Linux Foundation Europe) |
| E2 | **Arkada: FinalBurn Neo pored ScummVM-a** | ScummVM je već u Arkadi za klasične avanture; **FinalBurn Neo** mu se pridružuje za arkadne ploče. To su motori unutar Arkade, ne zasebni programi: Arkada pogleda igru i izabere motor (ScummVM za avanture, FinalBurn Neo za arkadne ploče, MAME za ostalo). FinalBurn Neo je pod nekomercijalnom licencom, pa je izborno preuzimanje iz Riznice, uz prikazanu licencu | Chrysalis, paket MorphOS zajednice koji je okupio takve motore (godinu treba proveriti); RetroArch i njegova jezgra (2010) | OpenEmu (macOS, 2013), Batocera |
| E3 | **NeoPhoto: režim za pikselsku umetnost** | Jedan prekidač pretvara foto uređivač u uređivač pikselske umetnosti: ograničena paleta (paleta Neo ikona od 16 boja, Amiga OCS 32 boje ili tvoja), mreža, četke od dela slike, kruženje boja i traka za animaciju. **RAW fotografije** otvaraju se kroz korak uvoza (LibRaw) sa ekspozicijom, balansom bele i ispravkama objektiva pre uređivanja | Deluxe Paint (Electronic Arts, Amiga, 1985); GrafX2 (Sunset Design, DOS, 1996, kasnije otvorenog koda i prenet na AmigaOS, MorphOS i AROS); SilkRAW, RAW konverter za MorphOS (detalj treba proveriti) | Aseprite (od 2001), Pro Motion, darktable (2009) za RAW |
| E4 | **Gramofon: dugme Produkcija** | **Produkcija** otvara, unutar Gramofona, softverski sintisajzer, step sekvencer i treker. Treker i bitmejker planirani u [MUSIC.sr.md](MUSIC.sr.md) (M4, M5) postaju ovaj režim umesto zasebnih programa; gotova pesma ide pravo u biblioteku | ProTrekkr (treker nastao iz NoiseTrekker-a, 2000-te, sa verzijama za AROS, AmigaOS i MorphOS; detalj treba proveriti); Amiga trekeri od Ultimate Soundtracker-a (1987) | GarageBand (2004), LMMS (2004), Renoise |
| E5 | **Domar: kartica Čišćenje („Neo Metlar”)** | Bez novog programa: Domar dobija karticu **Metlar** (čišćenje). Pokazuje šta može da ode i koliko mesta oslobađa: privremeni fajlovi, Kanta, stari zapisnici, keš, stare verzije sistema posle poslednje dve, duplirana preuzimanja. Ništa se ne briše pre nego što vidiš spisak; lični fajlovi se nikad ne diraju bez pitanja. Za šifrovanje foldera upućuje na Bravu (E7) | WitchCleaner, iz MorphOS paketa Chrysalis (detalj treba proveriti); upravljanje prostorom u macOS-u (2016) | CCleaner (2004), BleachBit (2008, čija su pravila čišćenja otvorena) |
| E6 | **DreamCatcher: tabele** | Kartica **Tabela** za jednostavne evidencije sa vezama između njih, bez SQL-a: kolekcija ploča, zadaci odeljenja, spisak pozajmica. Kolone sa tipom (tekst, broj, datum, slika, veza na drugu tabelu), obrasci, filteri i sačuvani pogledi; izvoz u CSV i ODS. Kolekcija i Školska klupa mogu da otvore iste tabele | MUIbase (Stefen Gutman, Amiga, 1990-te, nastao iz AmigaBase-a; kasnije na MorphOS-u; detalj treba proveriti) | FileMaker (1985), Microsoft Access (1992), LibreOffice Base, Airtable (2012) |
| E7 | **Brava: zaključaj folder** | Desni klik na folder › **Zaključaj**: fajlovi se šifruju na disku i otvaraju kao i obično dok si prijavljen; na drugom računaru ili na ukradenom disku ne mogu da se pročitaju. Ključ je u Ključaru, a ključ za oporavak se jednom odštampa ili sačuva. To je funkcija Brave, ne program | GiCryptoFileX na AROS One (detalj treba proveriti); Windows EFS (Windows 2000), šifrovane slike diska u macOS-u (Mac OS X, 2000-te); ispod Linux fscrypt (2015) | Cryptomator (2016), VeraCrypt (2013). macOS FileVault šifruje ceo disk, ne folder |

## Šta se time menja na drugim mestima

- [APP-NAMES.sr.md](APP-NAMES.sr.md): *Treker* i bitmejker više nisu zasebni programi; to je režim Produkcija u Gramofonu. Hydrogen ostaje izborni program iz Linux kutije za one koji ga žele.
- [FEATURES.sr.md](FEATURES.sr.md) nosi pravilo u spisku programa: prvo proširi program, pa tek onda dodaj novi.

## Demo i video

Za ovu grupu nema posebnog demoa: svaka stavka je režim nekog programa koji će dobiti svoj demo kad se taj program kodira. Pravilo je prikazano u spisku „Odakle je koja ideja” u demou *Napredne funkcije*.

## Koraci kodiranja i procena

Posle koraka 250 ([NEO-DOS.sr.md](NEO-DOS.sr.md)):

| Korak | Posao |
| --- | --- |
| 251 | Pregledač: drugi motor po kartici i po sajtu, zajednički obeleživači, Ključar i pravila Brave |
| 252 | Arkada: motor FinalBurn Neo iz Riznice, izbor motora po vrsti igre |
| 253 | NeoPhoto: režim pikselske umetnosti (paleta, mreža, četke, kruženje boja, traka za animaciju) i RAW uvoz preko LibRaw |
| 254 | Gramofon: režim Produkcija sa sintisajzerom, step sekvencerom i trekerom (zamenjuje zasebne programe M4 i M5); **prvi deo kodiran** (runda 13, 24. decembar 2026: `TREKER`, REAL-PC-TEST 4ch) |
| 255 | Domar: kartica Metlar, sa spiskom pre nego što se išta obriše **Prvi deo kodiran (17. decembar 2026), REAL-PC-TEST 4by.** |
| 256 | DreamCatcher: kartica Tabela, veze između tabela, obrasci, pogledi, CSV i ODS |
| 257 | Brava: zaključavanje foldera (fscrypt), ključ u Ključaru, ključ za oporavak; **prvi deo kodiran** (runda 13, 24. decembar 2026: `TREZOR`, REAL-PC-TEST 4ch) |

Oko **16 čovek-meseci**: motor pregledača 4, Arkada 0,5, NeoPhoto 3, Gramofon 3 (deo ranije procene za M4 i M5 prelazi ovde), Metlar 1, tabele 3, zaključavanje foldera 1,5.

Vidi i [FEATURES.sr.md](FEATURES.sr.md), [APP-NAMES.sr.md](APP-NAMES.sr.md), [MUSIC.sr.md](MUSIC.sr.md), [GAMES.sr.md](GAMES.sr.md), [CREATIVE-APPS.sr.md](CREATIVE-APPS.sr.md), [DREAMCATCHER.sr.md](DREAMCATCHER.sr.md), [TASKS.sr.md](TASKS.sr.md).
