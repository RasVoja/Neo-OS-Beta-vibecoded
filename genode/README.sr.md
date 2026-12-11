# Neo na Genode-u (proba)

Odluka 0001, dopunjena 11. decembra 2026: vlasnik je izabrao Genode (na
seL4 ili NOVA) kao smer jezgra. Tvrđava ostaje jezgro ISO-a dok se Genode
ne pokrene na vlasnikovom PC-ju; u ovoj fascikli Neo programi prelaze na
Genode.

- `neo-hello/`, `neo-echo-server/`, `neo-echo-client/` i `neo-dos-mini/`
  su obični neo-rt programi, prevedeni kao statičke biblioteke sa
  `genode` mogućnošću neo-rt-a (jedan Cargo workspace, `Cargo.toml`
  ovde). U njima nema Genode koda.
- **Neo DOS mini** je prvi pravi Neo program na Genode-u: čita redove
  komandi sa `read_input`, kao Neo DOS na Tvrđavi, i izvršava `VER`,
  `ECHO`, `CALC`, `RECNIK`, `JEZIK`/`LANG`, `HELP` i `KRAJ`/`ENDCLI` istim
  kodom kao Neo DOS (`neo_rt::calc`, `neo_rt::recnik`).
- `repos/neo/` je Genode repozitorijum:
  - `lib/neo_genode` je izvršna podrška koju povezuje svaka Neo
    komponenta. Ostvaruje sistemske pozive neo-rt-a Genode servisima:
    `exit` ide roditelju, `print` LOG sesiji, `sleep` Timer-u,
    `read_input` čvorovima `+ line | text: ...` iz podešavanja (Terminal
    sesija za kucanje dolazi sledeća), a pozivi portova (`find_port`,
    `new_port`, `send`, `try_send`, `recv`, `close`) serveru `neo_ports`.
    Svaki drugi poziv odgovara "nepoznat poziv", kao Tvrđava. Početne
    ručke komponente dolaze iz njenog podešavanja (`+ port | handle: 0 |
    name: echo | create: yes`); program traži `neo_ports` samo kad
    podešavanje ima port (ili `ports: yes`), jer od Genode-a 25 odbijena
    sesija zaustavlja komponentu.
  - `server/neo_ports` čuva portove svih Neo komponenti, po imenu.
  - `app/neo_hello`, `app/neo_dos_mini`, `app/neo_echo_server`,
    `app/neo_echo_client` su komponente programa.
  - `run/neo_hello.run`, `run/neo_dos_mini.run` (poredi ceo izlaz) i
    `run/neo_echo.run` (dva programa, 100 poruka kroz dva porta).
    Podešavanja su u Genode-ovom HID formatu.

## Pokretanje

Na Ubuntu 24.04:

```
scripts/setup-genode.sh ~/genode            # Genode 26.02, alati 25.05, portovi, build fascikla
GENODE_DIR=~/genode scripts/test-genode-x86_64.sh
```

`setup-genode.sh [fascikla] [oznaka] [adresa]` uzima i drugo izdanje, na
primer sa `https://codeberg.org/genodelabs/genode` (Genode je tamo prešao
posle 26.02). Test pušta `neo_hello` i `neo_dos_mini` na seL4 i na NOVA, a
`neo_echo` na NOVA (hpet tajmer u Genode 26.02 se ne gradi za seL4 iz
build fascikle). CI posao `genode` radi isto na svaku promenu `genode/` ili
neo-rt-a; još ne blokira merge.

Očekivani izlaz sadrži:

```
[init -> neo_hello] Hello from Rust on Genode!
[init -> neo_hello] find_port: not provided (as expected)
[init -> neo_dos_mini] 1.Genode:> CALC (2+3)*4
[init -> neo_dos_mini] 20
[init -> neo_dos_mini] polakorizacija: Optimizacija posle koje ništa nije brže, ali su svi mirniji.
[init -> neo_echo_client] echo client: 100 of 100 answers right
[init -> neo_echo_server] echo server: answered 100 messages
```

## Sledeće

Terminal sesija za kucanje (Neo DOS mini za tastaturom), signal iz
`neo_ports` umesto proveravanja, deljena memorija kao Genode dataspace-ovi,
pa servis ekrana kao klijent GUI sesije, i prvo pokretanje na vlasnikovom
WRX80 (Genode-ovi drajveri za USB, NVMe, AHCI, mrežu i HD Audio; Tvrđava
ne dobija nove).
