# Neo Boing Platinum OS: logo za društvene mreže i OS (2026-12-10)

Polazište je Vojinov predlog (platinasta kugla, plava orbita, „NEO BOING / PLATINUM OS”). Zadržao sam stil (platina, plava orbita, crna podloga, piksel boot), a ispravio ono što smeta.

## Šta je promenjeno

| Problem u predlogu | Rešenje |
|---|---|
| Monogram se čita kao „NS” ili „N3” | Čisto **N + B** sa zajedničkom nogom (varijanta B) |
| Sjajna kugla + „Boing” podseća na Amiga Boing Ball (zaštićen znak) | Ravan platinasti **disk sa plavim poljem**, bez senke „odskakanja” |
| Logo konkuriše Dijani | Dijana ulazi **u** znak (varijanta A); B je pomoćni znak |
| Mnogo sjaja, nečitljivo na 16–32 px | Ravnije boje, debeo obod, provereno na 256/64/32/16 px |
| Boot slika je samo sivi raster | Piksel znak 64×64 u boji + traka sa crvenim „otkucajima” |

## Tri varijante

| Varijanta | Šta je | Gde |
|---|---|---|
| **A · Dijana pečat** | Dijanina glava (iz assets/dijana, neizmenjena) u platinastom disku, plava orbita, crvena tačka u boji njene marame | Avatar na mrežama, OS logo, baner, kutija |
| **B · NB monogram** | N i B sa zajedničkom nogom, ista orbita i tačka | Favicon, ikona 16–32 px, dugme, vodeni žig |
| **C · Piksel 64×64** | A pretvoren u 10 boja, oštri pikseli | Boot ekran, Neo DOS, GRUB |

Predlog: **A kao glavni logo, B samo za sitne veličine, C za boot.**

## Srpski/Yugo ugao
- Ćirilička verzija loga: „НЕО BOING / ПЛАТИНУМ ОС” (BOING ostaje latinicom).
- Crvena tačka na orbiti = boja Dijanine partizanske marame (bez zvezde u znaku, zvezda ostaje samo na Dijani).
- Piksel varijanta je pozdrav Galaksiji (1983) i 8-bitnim boot ekranima.
- Slogan na baneru: „OS sa ljudskim licem · ОС са људским лицем”.

## Odluke (Vojin, 2026-12-10)
1. Glavni znak: **A + B + C** (A logo i avatar, B favicon 16–32 px, C boot).
2. Ćirilica: **BOING ostaje latinicom** („НЕО BOING / ПЛАТИНУМ ОС”), jer „Боинг” se čita kao Boeing.
3. Crvena tačka **ostaje**: liči na atom i blago namiguje na Boing kuglu (bez šahovnice).

## Fajlovi

Sve je u [assets/logo/](../assets/logo/): znakovi A, B i C (SVG), znak sa imenom latinicom i ćirilicom, avatari 800 px, baneri 1500 x 500 (SR i EN), boot slike 1920 x 1080, `pregled.png` i `tools/` (skripte; tekst je pretvoren u krive, font Inter Display, OFL).

## Slike za kanale

JPEG slike za kanale projekta (23. decembar 2026), u [assets/logo/social/](../assets/logo/social/), na jednoj ravnoj boji pozadine (#060b17):

| Fajl | Veličina | Gde |
|---|---|---|
| `NBPOS-logo-1024x1024.jpg` | 1024 x 1024 | avatar za Reddit i Telegram (znak A; staje u okrugli isečak) |
| `NBPOS-banner-2048x1152.jpg` | 2048 x 1152 | baner Odysee kanala (znak A sa imenom latinicom) |

Obe su napravljene od SVG fajlova iz ove fascikle; nema tuđih slika. Linkovi kanala su u README-u, odeljak *Zajednica*.

## Tihi ekran pokretanja (varijanta C u kernelu)

Od ove izmene pokretanje na PC-ju pokazuje samo logo (varijanta C, 64 x 64, nacrtan 3 ili 4 puta veći), ime, red izgleda i traku napretka. Traka se pomera sa svakim redom dnevnika pokretanja; svaki osmi deo je u crvenoj boji Dijanine marame.

| Taster ili stavka | Šta se vidi |
|---|---|
| Ništa | Logo i traka dok se ne pojavi radni sto |
| **Esc** tokom pokretanja (USB ili PS/2 tastatura, ili serijska linija) | Dnevnik pokretanja, sa svim što je do tada ispisano, ispod uobičajene glave |
| GRUB stavka „text only” ili „boot self-test”, ili `neo.log` u redu za pokretanje | Dnevnik od početka, kao do sada |
| Pad kernela (panic) | Uvek dnevnik |
| `BOOTLOG` u Neo DOS-u | Ceo dnevnik bilo kada posle pokretanja |

Podaci loga su u `fortress/src/logo64.rs`, napravljeni od `assets/logo/C-piksel-64.svg` skriptom `assets/logo/tools/make_logo_rs.py`.

## Inspirisano sa

| Ideja | Izvor | Platforma | Godina |
|---|---|---|---|
| Logo i traka, Esc pokazuje poruke | Plymouth | Linux (Fedora, Ubuntu) | 2008 |
| Opširno pokretanje na taster | Mac OS X, Cmd+V | Macintosh | 2001 |
| Piksel logo pri pokretanju | Galaksija | jugoslovenski kućni računar | 1983 |
