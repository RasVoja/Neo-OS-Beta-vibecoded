# Dve odvojene stvari: sistem i koncept idealnog računara

[English](CONCEPT-COMPUTER.md) · **Srpski** · Plan, 27. novembar 2026.

## Odluka

Vlasnik je odlučio da razdvoji dve stvari koje su u dokumentima, demoima i video snimcima bile pomešane:

1. **Operativni sistem** (Neo Boing Platinum OS, sa verzijom 1.0 kao prvim izdanjem, a posle nje 1.1, 1.2, 1.3 i kasnije). Radi na postojećem običnom x86_64 i ARM hardveru i **dominantna** je stvar u repozitorijumu, demoima i video snimcima.
2. **Koncept idealnog računara** (Neo 500, 2000, 4000, ručni NeoPocket, Neo paket, FPGA jezgra, Sunce stanica i tako dalje). Računar koji bi se isporučivao sa sistemom, prikazan **potpuno odvojeno**, označen kao konceptni hardver. Izdanje OS-a podešeno za ovaj hardver bilo bi samo optimizovana podverzija istog OS-a, ne posebno izdanje. U njemu je **Neo Boing Platinum samo jedna dodatna mogućnost**, a ne identitet celine.

**Ime.** Sistem je **Neo Boing Platinum OS** (odlučeno 18. novembra 2026) i stoji sam za sebe na bilo kom PC-ju ili ARM ploči. Na konceptnom računaru (konceptni hardver) unapred instaliran Neo Boing Platinum OS je jedna dodatna mogućnost mašine, pored njenih čipova, kertridža i ROM-a; mašina nikad nije uslov za sistem.

**Plan 9 u oba.** Sistem pozajmljuje od Plana 9 from Bell Labs (nazvanog po filmu Eda Vuda *Plan 9 from Outer Space*): „sve je fajl”, mrežni prenos fajlova `p9fs` (9P), Neo Razvodnik, uniju montiranja i imenski prostor po programu ([PLAN9.sr.md](PLAN9.sr.md)). Sve to je **sistem** i radi na običnim PC-jima. Na konceptnom računaru (konceptni hardver) isti `p9fs` bi bio način na koji ploče Neo 500, 2000 i 4000, NeoPocket i modul Satelit vide fajlove jedni drugih i pozajmljuju jedni drugima procesore, stari san Plana 9 o jednom sistemu raširenom preko mnogo mašina; ništa u sistemu ne čeka na to.

## Pravilo za svaki dokument, demo i video

| Pitanje | Ako da | Ako ne |
| --- | --- | --- |
| Radi li danas, ili može da radi na običnom PC-ju ili ARM ploči? | Pripada **sistemu**. Glavne strane, glavni demoi | Sledeće pitanje |
| Traži li hardver koji ne postoji (Neo ploče, čipovi, FPGA)? | Pripada **konceptu**. Odvojeno područje, oznaka „Koncept” | Pitati vlasnika |

Svaka konceptualna strana, demo i video pokazuje vidljiv natpis „Koncept: traži hardver koji ne postoji”. Strane sistema nikad ne pominju konceptualni hardver kao uslov. Sistem se pokazuje kako radi u QEMU-u ili na pravom PC-ju; koncept se pokazuje kao crteži.

## Amithlon i Umilator: zašto sistemu ne treba konceptni računar (dodato 29. novembra 2026)

Amithlon (Haage & Partner, 2002) i Umilator (početak 2000-ih, detalje treba proveriti) pokretali su Amiga sistem na običnim PC računarima, sa skraćenim Linuxom samo za hardver i Amiga sistemom iznad njega kao pravim operativnim sistemom. To je dokaz da podela na ovoj strani radi: **Neo Boing Platinum OS je nativni OS iznad Linux sloja za hardver (HAL), ne desktop unutar Linuxa**, pa mu ne treba poseban hardver. Konceptni računar bi samo omogućio da isti sistem odbaci taj pozajmljeni sloj i pređe na nativne drajvere za poznate čipove; to je mogućnost za budućnost, nikad uslov. Detalji: [ADVANCED.sr.md](ADVANCED.sr.md), odeljak *Amithlon i Umilator*.

## Predloženi raspored repozitorijuma

```
README.md             prvo sistem; jedna kratka uputa na koncept
docs/                 sistem: stanje, mogućnosti, planovi, pomoć (ovaj folder)
docs/html/…/demo/     demoi sistema (Ormar, Neo DOS, Pločice, Zgusni, Prvi Sto, jezici …)
concept/              idealni računar: svoj README, pregled, brošura, tehnička knjiga
concept/demo/         hardverski demoi (ploča, paket, Sunce stanica, FPGA)
```

Šest PDF-ova i HTML stranice koji su sada u `docs/pdf` i `docs/html` mešaju oba. Sređuju se u dva koraka:

1. **Rasecati** svaki na deo o sistemu i deo o konceptu (specifikacija i tehnička knjiga imaju jasan softverski i hardverski deo).
2. **Premestiti** hardverske delove i hardverske demoe u `concept/`.

**Urađeno 27. novembra 2026 (prvi korak):** README sada stavlja sistem na prvo mesto (korisnički vodič, demoi sistema, dokumenti o sistemu), a pregled, brošuru, tehničku knjigu, stranu o identitetu i demo „Neo za svakog” navodi u posebnom odeljku pod naslovom „konceptni hardver”. Svaki pomen Neo 500/2000/4000 u stranama planova nosi oznaku „(konceptni hardver)”. Sami dokumenti još nisu rasečeni ni premešteni; to je sledeći korak, fajl po fajl, da se ništa ne izgubi.

## Glavni demoi sistema

Već su u repozitorijumu i o sistemu: Ormar, Ormar Magelan, Neo DOS, Pločice, Zgusni, Prvi Sto, jezici, škola, vesti, Neo asistent (verzija 1.2), veza sa telefonom i beta priručnik. Oni postaju prvi red u spisku demoa.

## Drajveri na konceptnom računaru

Pravilo iz [NETWORK-DATA.sr.md](NETWORK-DATA.sr.md) (samo drajveri koji trebaju, svaki uređaj montiran namerno, drajveri opisani u `DEVS:`) je funkcija **sistema** i radi na svakom PC-ju i ARM ploči. Na konceptnom računaru (konceptni hardver) bilo bi samo lakše: izmenljiva Neo kartica i njen Autoconfig bi najavljivali svaku karticu sa sopstvenim opisom, kao Zorro kartice na Amigi, pa bi sistem pokrenuo pravi drajver bez traženja. To je dodatak konceptnog hardvera, nikad uslov za sistem.

## Video snimci

Repozitorijum čuva kopije videa u 720p u [docs/video/](video/), a spisak je u [VIDEOS.sr.md](VIDEOS.sr.md). Za njih važi isto pravilo: video snimci sistema pokazuju sistem kako radi; konceptualni video je odvojen, sa natpisom, a stariji videi o mogućnostima nose oznaku *Koncept · još nije napravljeno* na svakom kadru.

## Koncept video snimci (primljeni 27. novembra 2026)

Šest vlasnikovih koncept snimaka (ukupno oko 7 minuta): Neo promo, Neo identitet, Neo u svakodnevici, Neo ideje na delu, Neo aplikacije u radu i „Neo od klika do čipa”. Prikazuju koncept računara (ploča sa ARM-om, FPGA i VSA-6000, Studio u kutiji) zajedno sa mogućnostima sistema (Gramofon, Brava, igre, montaža). To je **koncept** materijal; razvrstava se fajl po fajl sa vlasnikom pre nego što se poveže iz README-a.

### Šta snimci znače za sistem (po prvom pogledu na kadrove)

- **Pripada sistemu (1.0 i kasnije, demo materijal):** Prvi Sto i izgled Neo Srebro, Gramofon, Brava (privatnost), polica sa igrama, montaža, tri zvučne teme (Kristal, Drvo, Čip), tri pisma sa ćirilicom i latinicom, pločice sa živim podacima, stanar Dijana (raspoloženja: dobro jutro, greška, spavanje).
- **Samo koncept računara (označiti kao koncept):** ploča sa ARM-om, FPGA i VSA-6000, ROM i NVMe kertridži, solarni panel i baterija, modeli Neo 500/2000/4000, „Studio u kutiji”.
- Snimci koji mešaju oba treba da se iseku ili da dobiju oznaku „koncept” pre nego što postanu glavni demo sistema. Gledani su kadrovi samo dva od šest snimaka; ostalo nije provereno.
