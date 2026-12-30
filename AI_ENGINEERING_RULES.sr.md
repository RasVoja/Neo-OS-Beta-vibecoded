# Inženjerska pravila za AI agente koji pišu kod

*English: [AI_ENGINEERING_RULES.md](AI_ENGINEERING_RULES.md)*

Svaka izmena Neo Boing Platinum OS-a, bilo da ju je napisao AI agent ili čovek, prolazi iste provere. O tome šta se prihvata odlučuju testovi, dokumenti o arhitekturi i odluke vlasnika, a ne to koliko autor zvuči sigurno. Ova pravila dopunjuju [CONTRIBUTING.sr.md](CONTRIBUTING.sr.md), *Pravila koja izmena mora da poštuje*; gde se razlikuju, važi strože pravilo.

*Inspirisano:* inženjerskom beleškom o Rust mikrojezgrima pripremljenom za projekat (decembar 2026), Linux kernel uputstvom `submitting-patches` (Linux, 2005) i seL4 kulturom „prvo dokaz” (NICTA, 2009). Srpski aspekt: stara navika JUS standarda „nema proizvoda bez izveštaja o ispitivanju”.

## Pravila

| # | Pravilo | Kako se proverava |
|---|---|---|
| 1 | **CI je zelen na poslednjem commitu** pull request-a pre spajanja. Zelen prolaz na ranijem commitu se ne računa. | Tok `boot` na poslednjem commitu PR-a |
| 2 | **Nikad ne briši, ne preskači i ne slabi test da bi CI bio zelen.** Popravi kod, ili promeni očekivane redove u istom commitu i napiši razlog u poruci commita. | Pregled izmene |
| 3 | **Nikad ne tvrdi da se sistem podiže bez viđenog podizanja.** „Podiže se u QEMU-u” traži izlaz test skripte; „radi na vlasnikovom PC-ju” traži vlasnikov izveštaj (REAL-PC-TEST). ARM ostaje „netestiran” dok ARM tester ne javi. | CI log ili vlasnikov izveštaj, link u PR-u |
| 4 | **Nikad ne tvrdi da je funkcija gotova bez dokaza:** test, red u CI-ju, snimak ekrana ili stavka test liste. Planirano se piše kao planirano. | Opis PR-a, `docs/PROGRESS.md` |
| 5 | **Svaka popravka greške dolazi sa regresionim testom** koji pada pre popravke i prolazi posle nje. Gde test još nije moguć (samo pravi hardver), dodaj stavku u test listu za pravi PC i napiši to. | Pregled izmene |
| 6 | **Nema tihih promena arhitekture jezgra.** Promena dizajna Tvrđave, modela prava (capabilities) ili interfejsa sistemskih poziva prvo traži pisani predlog u `docs/decisions/` i vlasnikovo „da”. | `docs/decisions/` |
| 7 | **Nema novog `unsafe` bez komentara `// SAFETY:`** koji kaže na kojoj se invarijanti zasniva. | Pregled izmene |
| 8 | **Nema promene značenja sistemskog poziva bez plana prelaska.** Dodaj novi poziv ili verziju umesto da tiho menjaš stari. | `docs/decisions/`, CONTRIBUTING *Dodavanje sistemskog poziva* |
| 9 | **Ne zamenjuj kod koji radi nagađanjem.** Stari put ostaje dok novi ne prođe iste testove. | CI |
| 10 | **Dokumenti na engleskom i srpskom zajedno**, u istom pull request-u; engleski bez ostataka srpskog, srpski latinicom. | Oba fajla u izmeni |
| 11 | **Piši „Win taster” / „Win key”**, nikad „Neo taster”, u dokumentima, testovima i svemu što OS ispisuje (`Win+Tab`, nikad `Neo+Tab`). | Pregled izmene |
| 12 | **Nema prečica na Z ili Y.** Ta dva tastera menjaju mesta između srpskog i engleskog rasporeda. Pre dodele proveri da je taster slobodan u `main`-u. | Pregled izmene |
| 13 | **Prvo x86_64.** AArch64 build mora da prođe; AArch64 test podizanja ne blokira spajanje. Nove funkcije stižu na x86_64 sa ARM stub-om koji se gradi. | CI posao `aarch64` |
| 14 | **Formatiranje i lint:** `cargo fmt --check` u korenu, `user/` i `loader/`; `cargo clippy` na jezgru (obe arhitekture), `user/` i `loader/`. Clippy-jeve deny provere obaraju prolaz; nova upozorenja popravi u kodu koji diraš. | CI poslovi `format` i `clippy` |
| 15 | **Slobodni brojevi koraka se proveravaju u `main`-u i u otvorenim pull request-ovima** pre nego što se uzme novi broj. | ROADMAP-1.0, otvoreni PR-ovi |
| 16 | **Dokumenti se menjaju zajedno sa kodom**: `docs/PROGRESS.md`, stranica pomoći programa i test lista, u istom pull request-u. | Pregled izmene |

## Šta ovaj fajl ne radi

- Ne menja jezgro ni njegov plan. Redosled rada ostaje u [docs/ROADMAP-1.0.sr.md](docs/ROADMAP-1.0.sr.md).
- Ne podiže granicu CI-ja za stari kod preko noći: clippy upozorenja u postojećem kodu se popravljaju kad se taj kod dira.
- Kriterijumi za izdanje 1.0 su u [docs/ROADMAP-1.0.sr.md](docs/ROADMAP-1.0.sr.md), *Kriterijumi za izdanje 1.0*.
