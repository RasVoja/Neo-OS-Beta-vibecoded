# Stanari

[English](RESIDENTS.md) · **Srpski** · Plan, 27. novembar 2026, dopunjeno 10. decembra 2026.

Dijana je prvi stanar i podrazumevani logo; logo sistema prati stanara kog izabereš (korak 624). Ostali stanari su **naši sopstveni likovi**, koje crtamo mi, da prava ostanu kod projekta: Prasence mangulica, Mačka i Šimpanza, biraju se u Neo meniju.

**Otpalo (odluka vlasnika, 5. decembar 2026):** Zmija iz pesme „Ide zmija” (DJ Nick) više nije kandidat za stanara, jer ne možemo dobiti potrebna prava. Njen koncept, demoi, videi i mesto `running-snake-djnick` su uklonjeni. Tema Kristal ostaje kao predlog izgleda, uz navođenje autora (vidi dole); Kristal ne donosi svoj lik, a domaćin je Dijana kao u svakom izgledu.

## Šta je stanar

Paket animacija, zvukova i pravila napravljen alatom iz Neo SDK-a. Dobija samo događaje iz sistema; ne vidi fajlove ni mrežu i ne prikazuje reklame. Stanari se kupuju jednom i bez pretplate; stanari zajednice su besplatni pod slobodnom licencom; poznati likovi traže zvaničnu licencu.

## Šta treba svakom licenciranom stanaru

| # | Šta | Napomena |
| --- | --- | --- |
| 1 | **Pisana licenca** | Samo lik, samo za ovaj OS, prvo test faza. Pre potpisivanja advokat za intelektualnu svojinu u Srbiji |
| 2 | **Ko drži prava** | Lik, pesma (kompozicija, tekst) i snimak mogu pripadati različitim ljudima. Kratka pisana potvrda ko je vlasnik čega |
| 3 | **Crtež** | Ko crta, i pisan prenos ili licenca od tog autora. Pixel, vektorska i animirana verzija, kao kod Dijane |
| 4 | **Muzika** | Najbezbednije: ne isporučivati je. Stanar pleše uz sve što svira u Gramofonu (prepoznavanje ritma) |
| 5 | **Okvir za stanare** | Tok događaja, format paketa (sprajt list, atlas, fajl pravila), alat u Neo SDK-u, izbor u Podešavanjima, stavka u prodavnici. Još nije napravljen; dolazi sa radnom površinom |
| 6 | **Pravila test builda** | Zatvoreno testiranje sa imenovanim testerima, označeno TEST, sa datumom isteka. Fajlovi licenciranog stanara žive u **odvojenom paketu sa sopstvenim fajlom licence**, nikad u javnom GPL repozitorijumu |
| 7 | **Licence držati odvojeno** | GPL pokriva Neo-ov kod. Ne daje pravo na licencirani lik, a ta licenca ne daje pravo nad kodom |

## Izbor stanara (10. decembar 2026)

Vlasnik je izabrao **sva tri** predloga, uz izbor u meniju. Koraci 620 do 624 u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), još nisu kodirani.

| Stanar | Lik | Srpski ugao | Traka napretka (PB7) |
| --- | --- | --- | --- |
| **Dijana** (podrazumevano) | Baset: spava, njuši, šali se | Crvena partizanska marama | Šeta po traci, sedne na kraju |
| **Prasence mangulica** | Kovrdžavo; njuška fajlove kao tartufe, valja se u Kanti, nakostreši se pri grešci | Stara kovrdžava rasa sa Zasavice i iz Vojvodine | Kaska po traci, kovrdže se kovrdžaju kako se puni |
| **Mačka** | Spava na Traci, juri kursor, prede kad je posao gotov | Mačka iz srpske avlije; ime daje korisnik | Skoči na punjenje na kraju |
| **Šimpanza** | Nosi alat i „popravlja” stvari; kod kuće u Neo DOS-u i Alatnici | Mig na čuvenu šimpanzu iz beogradskog Zoo vrta koja je bežala, bez njenog imena | Gura punjenje kao tačke |

**Gde se bira:** Neo meni › Stanar i pull-down Podešavanja › Stanar (Dijana, Prasence mangulica, Mačka, Šimpanza, bez stanara). Čuva se u `ENV:resident`. **Logo prati izbor** (korak 624): glava stanara u platinastom disku na Traci, u Neo meniju, O sistemu i Pomoći, i piksel verzija 64 x 64 na ekranu pri paljenju; NB monogram ostaje isti, a *bez stanara* prikazuje samo monogram. Svaki stanar dobija i odeću za svaki izgled, kao Dijana u Korenju. Javni brend projekta ostaje Dijana. Dečji profili imaju isti izbor. Kad je izabrana mangulica, gozba u temi *Ја волим Србију* podrazumevano stavlja jagnje ili gibanicu na ražanj, ne prase.

Inspirisano sa: Clippy (Office 97, 1997), Neko (Mac, 1989), Tamagotchi (1996); BonziBuddy (Windows, 1999) je ono što izbegavamo: bez reklama, bez podataka.

## Stanari kodirani (24. decembar 2026, runda 10, koraci 620 do 624)

| Stanar | Krajnji korisnik | Napredni korisnik |
| --- | --- | --- |
| Dijana (podrazumevano) | Prikaz › *Stanar (sledeći)*, ili Neo meni | `STANAR dijana` (EN `RESIDENT`) |
| Prase mangulica | ista stavka menija, jedan klik jedan stanar | `STANAR piglet` |
| Mačka | | `STANAR cat` |
| Šimpanza | | `STANAR chimp` |
| Niko (monogram NB na Traci) | | `STANAR none`, `STANAR NEXT` |

- Svaki stanar ima dvanaest slika (64 x 48) i svoju glavu za logo na Traci (624); pravi ih `scripts/make-residents.py` u `user/neo-gfx/src/residents.rs`, a list sa svim slikama je `assets/residents/residents-sheet.png`.
- Izbor se čuva u `ENVARC:resident` i vraća se posle starta; oznaka stola 47.
- Ukrasi izgleda Korenje i Srbija (kapa, ražanj) ostaju samo uz Dijanu.

## Tvoj sopstveni stanar: tvoj pas sa fotografija ili veb kamere (23. decembar 2026)

Vlasnik je tražio više prilagođavanja: ubaci svog psa (ili mačku, ili igračku) kao stanara, sa fotografija ili iz jednog snimka veb kamere, sa imenom po želji. Koraci **1218 do 1221** u [ROADMAP-1.0.sr.md](ROADMAP-1.0.sr.md), verzija 1.1, oko 6,25 č-m, još nije kodirano.

| Korak | Šta | Krajnji korisnik | Napredni korisnik |
| --- | --- | --- | --- |
| 1218 | Od 1 do 7 fotografija: oflajn isecanje, set poza za sedam stanja, ime, zvuci | Prevuče nekoliko fotografija i dobije psa | Uređuje isecanje, poze i fajl pravila u `ENVARC:residents/<ime>/` |
| 1219 | Iz jednog snimka veb kamere: ekran za pristanak, provera svetla, kratak niz kadrova, kamera se sama gasi | Okrene kameru i kaže „da” | Broj kadrova, tajmer, ručni izbor kadrova |
| 1220 | Ime sa srpskim padežima, glas, koliko često priča, poruke koje se menjaju (SR i EN) | Da ime i izabere koliko često priča | Svaki red poruke, visina glasa, sopstveni lavež, `RESIDENT SAY` |
| 1221 | Stanar po profilu; deljenje samo uz „da” drugog profila; roditeljsko zaključavanje u Dečjoj sobi | Svaki član porodice ima svog | Deljenje, zaključavanje, podešavanje komandom |

**Pravila.** Stanar po želji menja samo pomoćnika na stolu; **Dijana ostaje logo** (glava na Traci, O programu, ekran za pokretanje, README, promocija), a korak 624 ne važi za stanare po želji. Fotografije i snimci sa veb kamere nikad ne napuštaju računar, isecanje radi oflajn, a izvorne slike se brišu kad se korak završi, osim ako osoba štiklira *Zadrži fotografije*. Stanar po želji napušta računar samo kad ga osoba izveze. Osoba nađena u kadru veb kamere iseca se posle pitanja; Mozak ne uči iz ovih slika.

## Mesto za gosta u izgledu Korenje

Korak 384 je napravio prazno mesto za gosta pored gramofona na pločici Gramofon, gde gost stanar može da pleše dok ploča svira. Od 10. decembra 2026. zove se `resident.guest = "roots-guest"` i ostaje prazno dok ne nacrtamo našeg drugog stanara.

## Autor teme Kristal

Crystal (AmigaOS 4 skin) © Nikola Tomić (DJ Nick, Nykk Deetronic), Deetronic Design Studio, 2012-2013. Neo izgled Kristal dolazi samo uz njegovu pisanu licencu; do tada ga ne crtamo i ne imitiramo. Njegov rad: [deetronic.rs](https://deetronic.rs/), [o autoru](https://deetronic.rs/about/), [Behance](https://www.behance.net/djnick).

## Redosled

Prvo okvir za stanare sa Dijanom; zatim tri stanara iz koraka 621 do 623; licencirani likovi tek posle toga, svaki uz pisanu licencu.
