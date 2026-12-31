# Kako doprineti Neo Boing Platinum OS-u

*English: [CONTRIBUTING.md](CONTRIBUTING.md)*

Hvala što želiš da pomogneš. Ovo uputstvo objašnjava kako se sistem gradi i testira, kako je kod raspoređen i kako se dodaje program ili servis. Opisuje kod kakav je danas: **Tvrđava (Fortress)**, malo početno jezgro napisano u Rustu. Ono se podiže na x86_64 (PC) i na AArch64 (QEMU-ova mašina `virt`) i pokreće programe u korisničkom režimu. Šta je koji korak dodao piše u [docs/PROGRESS.md](docs/PROGRESS.md) (na engleskom).

## Šta ti treba

- **Rust** preko `rustup`-a. `rust-toolchain.toml` bira stabilni kanal i oba cilja bez operativnog sistema (`x86_64-unknown-none`, `aarch64-unknown-none`), a `rustup` ih instalira pri prvom građenju.
- **QEMU**: `qemu-system-x86` i `qemu-system-arm` (imena paketa na Debianu i Ubuntuu).
- **Python 3** za male pomoćne skripte. `scripts/make-font.py` traži još Pillow i font DejaVu Sans Mono, ali samo ako menjaš font.
- Unix školjka. CI koristi Linux, a macOS bi trebalo da radi.

## Građenje i testiranje

```sh
./scripts/test-boot-x86_64.sh    # gradi sve, podiže sistem 5 puta, proverava izlaz
./scripts/test-boot-aarch64.sh   # isto na AArch64, 7 podizanja
```

Svaka skripta gradi jezgro i korisničke programe. Zatim podiže QEMU sa različitim komandnim linijama jezgra: samoproveru, namerne padove i Neo DOS sesije otkucane preko QEMU-ovog monitora. Proverava svaki red koji očekuje i završava se sa `BOOT TEST PASSED`. CI (`.github/workflows/boot.yml`) pokreće obe skripte na svaki push i pull request, a proverava i formatiranje.

### Prvo AMD64, ARM kasnije

Pravilo vlasnika od 3. decembra 2026: prvo se usavršava x86_64 (AMD64), a puno testiranje ARM-a dolazi na kraju.

| Šta | Pravilo |
| --- | --- |
| Građenje za AArch64 | Mora da prođe u CI-ju, kao i do sada |
| Test podizanja na AArch64 | Radi u CI-ju, ali pad ne blokira merge (vidi se kao upozorenje) |
| Nove funkcije | Prvo za x86_64; na AArch64 jednostavna verzija "još nije tu" iza `cfg` |

AArch64 kod se i dalje gradi i podiže na svaki push, pa se odstupanja vide rano; samo ne blokira merge dok niko ne može da testira ARM hardver.

Da sam isprobaš sistem:

```sh
./scripts/run-x86_64.sh neo.shell   # Neo DOS na serijskoj konzoli; iz QEMU-a se izlazi sa Ctrl-A, X
```

Neo DOS sa slikom za podizanje i ekranom pokreće se sa istim QEMU opcijama koje koriste test skripte (`-initrd`, a na AArch64 i `-device ramfb`). Umesto `-display none` otvori QEMU prozor, pa ćeš videti radnu površinu i moći da koristiš miš.

### Slika za podizanje na PC-ju

```sh
./scripts/make-usb-image.sh        # target/neo-x86_64.iso, za PC sa BIOS-om i UEFI-jem
./scripts/test-usb-x86_64.sh       # podiže tu sliku sa BIOS-om i sa UEFI-jem i pokreće samoproveru
```

Slika je hibridni ISO: GRUB učitava Tvrđavu preko Multiboot2, a sliku za podizanje kao modul. Podigni je u QEMU-u (`qemu-system-x86_64 -machine q35 -m 512M -cdrom target/neo-x86_64.iso`) ili je upiši na USB fleš. Prva stavka menija pokreće radnu površinu i Neo DOS, druga samoproveru. Potrebni su `grub-pc-bin`, `grub-efi-amd64-bin`, `xorriso`, `mtools` i, za UEFI test, `ovmf`. Na pravom PC-ju radna površina se pojavljuje na ekranu koji podesi GRUB (UEFI GOP ili VBE); kucanje i miš rade sa USB tastaturom i mišem uključenim direktno u PC (xHCI, boot protokol) ili sa PS/2.

Reči na komandnoj liniji jezgra:

| Reč | Šta radi |
| --- | --- |
| `neo.test` | Pokreće sve samoprovere, pa izlazi iz QEMU-a sa statusom 33 ako su sve prošle |
| `neo.shell` | Pokreće servise za ekran i tastaturu i Neo DOS |
| `neo.test=pagefault`, `=stackoverflow`, `=undefined` | Namerno ruši sistem, da se proveri izveštaj o padu |

## Kako je kod raspoređen

| Putanja | Šta je tu |
| --- | --- |
| `fortress/src/main.rs` | Zajednički početak: spisak modula, `run_shell`, rukovalac panike |
| `fortress/src/start_x86_64.rs`, `start_aarch64.rs` | Put podizanja i spisak samoprovera za svaku arhitekturu |
| `fortress/src/arch/` | Procesor, prekidi, tajmer i tabele stranica po arhitekturi |
| `fortress/src/mem/` | Deljenje okvira memorije i hip jezgra |
| `fortress/src/sched.rs`, `ipc.rs` | Niti, spavanje i parkiranje; portovi za poruke |
| `fortress/src/process.rs`, `syscall.rs` | Programi, njihove sposobnosti (handle-ovi) i sistemski pozivi; tabela poziva je na vrhu `syscall.rs` |
| `fortress/src/irq.rs`, `input.rs`, `pointer.rs` | Prekidi predati drajverima u korisničkom režimu, otkucani unos, pokazivač miša |
| `fortress/src/display.rs`, `virtio_*.rs`, `bootfs.rs`, `diskfs.rs` | Uređaji i sistemi datoteka |
| `fortress/src/*_tests.rs` | Samoprovere zajedničke za obe arhitekture |
| `user/` | Korisnički programi (poseban Cargo workspace), sa `neo-rt`, bibliotekom za izvršavanje, `neo-gfx`, za crtanje, tekst i prozore, `neo-keys`, za rasporede tastature, i `neo-ring`, za prstenove u deljenoj memoriji za velike poruke (ta dva koristi i jezgro) |
| `scripts/` | Skripte za građenje, podizanje i testiranje |

`build.rs` jezgra gradi workspace `user/` i ugrađuje programe koji trebaju samoproverama. `scripts/make-bootfs.sh` pakuje ostale u sliku za podizanje (`-initrd`) i na disk.

## Pravila koja izmena mora da poštuje

1. **Obe test skripte prolaze.** Ako izmena menja ono što podizanje ispisuje, u istom commit-u ažuriraj očekivane redove.
2. **Bez upozorenja.** Građenje je bez upozorenja; neka tako i ostane.
3. **Formatirano sa `cargo fmt`.** `rustfmt.toml` dozvoljava redove do 120 znakova. Pokreni `cargo fmt` u korenu i u `user/`.
4. **Ništa ne curi.** Svaka samoprovera koja pokrene program proverava da se broj okvira memorije i broj niti vrate na staro. Tako radi i u novim testovima.
5. **Drajveri žive u korisničkom režimu kad god mogu.** Drajver dobija tačno one sposobnosti koje mu trebaju (portove, liniju prekida, memoriju uređaja) i ništa više. Drajveri u jezgru (`virtio_blk`, `virtio_input`) su privremeni, dok DMA baferi ne počnu da se dele kao sposobnosti.
6. **Komentari kažu zašto.** Svaka datoteka počinje pasusom `//!` o tome čemu služi. Kod i komentari su na engleskom, jednostavnom, da ga početnik prati.
7. **Jedan korak po pull request-u,** uz kratak unos u `docs/PROGRESS.md`: šta se promenilo i kako je testirano.
8. **Clippy bez grešaka.** CI pokreće `cargo clippy` na jezgru (x86_64 i AArch64), `user/` i `loader/`; nova upozorenja popravi u kodu koji diraš.
9. **AI agenti koji pišu kod poštuju [AI_ENGINEERING_RULES.sr.md](AI_ENGINEERING_RULES.sr.md)** (CI zelen na poslednjem commitu, nema tvrdnje o podizanju bez viđenog podizanja, regresioni test uz svaku popravku).
10. **Svaka nova funkcija donosi jedno poboljšanje za krajnjeg korisnika i jedno za prilagođavanje** (vlasnik, 23. decembar 2026). Njen korak u jednom redu kaže šta postaje lakše nekome ko nikad ne otvara Prefs, a u jednom redu šta čovek može da promeni, skriptuje ili isključi, i prolazi listu od deset tačaka u [docs/EASY-EVERY-DAY.sr.md](docs/EASY-EVERY-DAY.sr.md).
11. **Opšti GUI princip** (vlasnik, 24. decembar 2026). Svaka nova opcija dobija kontrolu po vrsti izbora (prekidač za uključeno i isključeno, dugmad za dva ili tri izbora, padajuću listu za više, klizač ili polje za broj ili vreme), ide u pravu grupu svog menija (retka opcija je stručna stavka), dobija mesto u Podešavanjima sa ikonicama i u *Više opcija…* svog menija, i radi iz Neo DOS-a i Neo BASIC-a. Vidi [docs/ROADMAP-1.0.sr.md](docs/ROADMAP-1.0.sr.md) (uvod) i [docs/MENU-GROUPING.sr.md](docs/MENU-GROUPING.sr.md).
12. **Moderno lice, retro duša** (vlasnik, 31. decembar 2026). Svaki native program ima jedan prozor sa sobama, bilo koju veličinu sa glatkim slovima, početni ekran sa receptima, komande po poslu, pregled pre izbora, vidljivu Istoriju, Alt+Q, radne prostore (*Jednostavno* podrazumevano), prevlačenje i dodir, izgled OS-a sa prekidačem *Retro*, isto u Neo DOS-u i Neo BASIC-u, i brz je i pristupačan (P1 do P12); koristi Neo ljusku programa u `neo-ui.library` (korak 1753). Vidi [docs/SOUNDBOX-MODERN.sr.md](docs/SOUNDBOX-MODERN.sr.md).

## Dodavanje korisničkog programa

1. Kopiraj `user/hello-rust` u `user/<ime>` i promeni ime paketa u njegovom `Cargo.toml`.
2. Dodaj `<ime>` u `members` u `user/Cargo.toml`.
3. Napiši `neo_main() -> i64`. Za prozor koristi `neo_gfx::Window::open` (vidi `user/hello-window`). Vrednost koju vrati je izlazni kod. `neo-rt` daje `print`, portove, datoteke, `sleep` i ostalo. Handle-ovi su numerisani od 0, redom kojim ih je jezgro ili roditelj predao.
4. Da bi ušao u sliku, dodaj ga u spisak programa u `scripts/make-bootfs.sh`. Taj spisak je zajednički za obe arhitekture, a postoji i poseban spisak samo za x86_64. Zatim ažuriraj broj datoteka koji test skripte očekuju (`N files`).
5. Neo DOS ga onda pokreće sa `RUN <ime>`.

## Dodavanje servisa

Servis je program koji jezgro pokrene sa sposobnostima. `display.rs` je najkraći potpun primer:

- **Sposobnosti.** Napravi njihov spisak (`Cap::Mem`, `Cap::io`, `Cap::Irq`, port sa `RIGHT_RECV` kao kontrolni port, i tako dalje).
- **Pokretanje.** Pokreni ga sa `process::spawn_elf` i sačuvaj port, da bi jezgro moglo da mu se obrati ili da ga zaustavi.
- **Samoprovera.** Napiši je: pokreni servis, spolja proveri šta radi (piksele, bajtove, poruke), zaustavi ga i proveri da ništa nije iscurelo. Dodaj je u spisak samoprovera svake arhitekture na kojoj servis radi.
- **Očekivani red.** Red koji test ispisuje dodaj u test skriptu.

## Dodavanje sistemskog poziva

1. Uzmi sledeći slobodan broj. Dodaj ga u `match` u `syscall_dispatch` i u tabelu na vrhu `syscall.rs`.
2. Prvo proveri vrstu sposobnosti iza handle-a. Pogrešna vrsta vraća `ERR_DENIED`, a nepostojeći handle `ERR_BAD_HANDLE`.
3. Dodaj omotač u `neo-rt`, sa dokumentacionim komentarom.
4. Testiraj ga kroz program, ne samo iz jezgra.

## Odakle početi

Plan je u `docs/PROGRESS.md`, pod "Next steps". Dvanaest prvih zadataka, svaki sa svojim testom, je u [docs/STARTER-TASKS.sr.md](docs/STARTER-TASKS.sr.md). Neki od njih:

- Dopunjavanje imena fajlova tasterom Tab u Neo DOS-u, ili nov raspored u `user/neo-keys`.
- Nove Neo DOS komande u `user/neodos`, na primer `TIME` ili `MEM`.
- Više znakova u fontu (`scripts/make-font.py`), na primer srpska ćirilica.
- Još jedan test za putanju greške koja još nije pokrivena.

## Pišite nam

Pitanja pre prve izmene su dobrodošla u [Telegram grupi](https://t.me/neoboing) ili na [Reddit-u r/neoboing](https://www.reddit.com/r/neoboing/); greške i predlozi idu u GitHub issues. Video snimci su na [Odysee-ju](https://odysee.com/@RasVoja:f).

## Licenca

Ovaj i javni repozitorijum su pod GNU GPL verzijom 3 ili kasnijom (vidi `LICENSE`). Doprinosom pristaješ da tvoj doprinos bude objavljen pod tom licencom.
