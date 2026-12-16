# Mozak: uči sa tobom, ne umesto tebe

[English](BRAIN.md) · **Srpski** · Plan, 16. decembar 2026. · **[lite]** pamćenje u 1.1, govor u 1.2

> ***Uči sa tobom, ne umesto tebe.***

**Mozak** je deo Neo Boing Platinum OS-a koji pamti i povezuje: tvoje projekte, ljude, fajlove, navike i ono što već znaš. Radi u potpunosti na tvom računaru, bez naloga i bez oblaka. **Nije čet-bot** i **nije model iz oblaka neke kompanije**: takav model nije ugrađen u NBPOS, po pravilu. Kad želiš slobodan razgovor i glas, Mozak govori preko **Neo asistenta** (*Pitaj Neo*), otvorenog modela na tvom računaru, isključenog dok ga ne uključiš (verzija 1.2, koraci 668 do 672, [FEATURES.sr.md](FEATURES.sr.md) odeljak 3d).

Stanje: plan. Ništa još nije kodirano; tačni koraci se dogovaraju i biće upisani u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md) kad budu usvojeni.

## Dva sloja

| Sloj | Šta radi | Treba li AI model | Verzija |
| --- | --- | --- | --- |
| **Pamćenje** | Graf činjenica i veza: projekti, ljudi, fajlovi, navike (kad radiš, koje programe koristiš zajedno), tvoje reči i tvoj nivo u svakoj oblasti | Ne, radi na svakom PC-ju | 1.1 |
| **Pravila** | „Kad uradiš X, ponudi Y”, jednom i tiho; predlozi iz navika; nikad sam ništa ne pokreće | Ne | 1.1 |
| **Govor** | Razume slobodan tekst i glas i piše objašnjenja | Da, samo Neo asistent na tvom računaru, podrazumevano isključen | 1.2 |

## Šta dobijaš

- **„Neo, uradi …”**: rečenice na srpskom i engleskom, na primer *Neo, napravi tabelu troškova*. Mozak uvek prvo pokaže **plan** i čeka tvoju potvrdu. Neo DOS blizanac: `NEO DO "…"`, `NEO PLAN "…"`.
- **Pokaži mi kako**: meniji i dugmad zasvetle korak po korak, sve do klika, a klikćeš ti. Ili *Radi sa mnom* (korak po korak), ili *Uradi* posle jedne potvrde.
- **Radi sa tvojim programima**: preko portova programa (ARexx model), Neo Razvodnika i DreamCatcher tabli; rezultat se vraća kao čvor na tabli, sa vezom *napravljeno od* ([DREAMCATCHER.sr.md](DREAMCATCHER.sr.md)).
- **Šta znam o tebi**: strana u Podešavanjima gde vidiš, menjaš i brišeš sve što Mozak pamti, sa dugmetom **Zaboravi ovo** na svakoj stavci. Neo DOS: `BRAIN SHOW`, `BRAIN FORGET`.
- **Tvoj Mozak je tvoj**: šifrovan fajl koji možeš da preneseš na drugi Neo računar; ključ ostaje kod tebe. Svaki profil (dete, običan, profesionalac) ima svoj Mozak.
- **Dijana je lice**: oblačić, zvuk, izraz. Uvek jasno program, nikad lažna osećanja.

## Protiv „truljenja mozga”

| Pravilo | Kako radi |
| --- | --- |
| **Prvo ti** | Kod zadataka za učenje Mozak prvo pita šta bi ti probao |
| **Lestvica pomoći** | Nagoveštaj › Objašnjenje › Primer › Rešenje, jedno dugme po jedno; nikad odmah odgovor |
| **Utvrđivanje** | Ono što si naučio vraća se posle 1, 3 i 7 dana kao kratko pitanje, samo ako želiš |
| **Bez zavisnosti** | Bez nizova dana, bez poena, bez obaveštenja koja te vuku nazad; dnevno ograničenje ako želiš |
| **Po nivou** | Dete dobija nagoveštaje; običan korisnik do primera; profesionalac sve, i *Uradi* |
| **Pametan, ne samostalan** | Najviše jedan tih predlog na sat po programu, nikad iskačući prozor, nikad sam ništa ne šalje sa računara; svaka promena ide u Domarov dnevnik i može da se poništi |

Uzor je dobar šahovski trener, a ne proročište: igra na tvom nivou, posle pokaže gde si pogrešio i zašto, i ponudi bolju varijantu, ali ne igra umesto tebe.

## Parole

| Parola | Gde |
| --- | --- |
| **Uči sa tobom, ne umesto tebe.** | Parola Mozga, u O programu, Podešavanjima i promociji |
| **OS sa ljudskim licem.** | Vizija celog sistema |
| **Raste sa tobom. Po tvojoj meri.** | Dodavanje i uklanjanje funkcija, profili po uzrastu i nivou |

## Srpski ugao

- Mozak govori srpski, latinicom i ćirilicom, i pamti koje pismo koristiš.
- **Tesla režim**: „vidi mašinu pre nego što je napraviš”, prvi pogled na objekte u prostoru u prikazu mape.
- Pravoslavni i državni praznici u kalendaru; primeri za Neo školu iz srpskog nastavnog plana.

## Inspirisano

| Izvor | Platforma | Godina |
| --- | --- | --- |
| ARexx (programi razgovaraju) | Amiga | 1987 |
| Apple Guide oznake (*Pokaži mi*) | Mac OS 7.5 | 1994 |
| TheBrain (PersonalBrain), mapa povezanih misli | Windows | 1998 |
| Lajtnerova kutija (ponavljanje sa razmakom) | papirne kartice | 1972 |
| SuperMemo | DOS, Windows | 1987 |
| Plan 9 razvodnik (plumber) | Plan 9 | 1992 |
| Dobar šahovski trener | svuda | oduvek |

## Gde je u sistemu

- **Start meni**: Neo meni › Mozak › *Šta znam o tebi*. **Padajući meni**: svaki program, Pomoć › *Pokaži mi kako*.
- **Logička imena**: `BRAIN:` (na `ENVARC:brain/`), biblioteka `neo-brain.library` u `LIBS:` (Amiga model, [AMIGA.sr.md](AMIGA.sr.md)).

Vidi i: [DREAMCATCHER.sr.md](DREAMCATCHER.sr.md) · [LEARNING.sr.md](LEARNING.sr.md) · [KIDS.sr.md](KIDS.sr.md) · [FEATURES.sr.md](FEATURES.sr.md)
