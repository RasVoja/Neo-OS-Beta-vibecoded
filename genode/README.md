# Neo on Genode (trial)

Decision 0001, as amended on 11 December 2026: the owner chose Genode
(on seL4 or NOVA) as the kernel direction. Fortress stays the kernel of the
ISOs until Genode boots on the owner's PC; this folder is where Neo
programs move to Genode.

- `neo-hello/`, `neo-echo-server/`, `neo-echo-client/` and `neo-dos-mini/`
  are ordinary neo-rt programs, built as static libraries with neo-rt's
  `genode` feature (one Cargo workspace, `Cargo.toml` here). They contain
  no Genode code.
- **Neo DOS mini** is the first real Neo program on Genode: it reads
  command lines with `read_input`, as Neo DOS does on Fortress, and runs
  `VER`, `ECHO`, `CALC`, `RECNIK`, `JEZIK`/`LANG`, `HELP` and `KRAJ`/`ENDCLI`
  with the same code as Neo DOS (`neo_rt::calc`, `neo_rt::recnik`).
- `repos/neo/` is a Genode repository:
  - `lib/neo_genode` is the runtime every Neo component links. It
    implements neo-rt's system calls with Genode services: `exit` goes to
    the parent, `print` to the LOG session, `sleep` to the Timer,
    `read_input` to the `+ line | text: ...` nodes of the config (a typed
    Terminal session comes next), and the port calls (`find_port`,
    `new_port`, `send`, `try_send`, `recv`, `close`) to the `neo_ports`
    server. Every other call answers "unknown call", as Fortress does for
    a call it lacks. A component's starting handles come from its config
    (`+ port | handle: 0 | name: echo | create: yes`), the way Fortress
    hands a program its handles; a program asks for `neo_ports` only when
    its config has a port (or `ports: yes`), because since Genode 25 a
    denied session stops the component.
  - `server/neo_ports` holds the ports of all Neo components, by name.
  - `app/neo_hello`, `app/neo_dos_mini`, `app/neo_echo_server`,
    `app/neo_echo_client` are the programs' components.
  - `run/neo_hello.run`, `run/neo_dos_mini.run` (which compares its whole
    output) and `run/neo_echo.run` (two programs, 100 messages through two
    ports). The configs are in Genode's HID format.

## Running it

On Ubuntu 24.04:

```
scripts/setup-genode.sh ~/genode            # Genode 26.02, tool chain 25.05, ports, build dir
GENODE_DIR=~/genode scripts/test-genode-x86_64.sh
```

`setup-genode.sh [dir] [tag] [url]` takes another release, for example one
from `https://codeberg.org/genodelabs/genode` (Genode moved there after
26.02). The test runs `neo_hello` and `neo_dos_mini` on seL4 and on NOVA,
and `neo_echo` on NOVA (Genode 26.02's hpet timer does not build for seL4
from a build directory). The CI workflow `genode` does the same on every
change to `genode/` or neo-rt; it does not block a merge yet.

The expected output includes:

```
[init -> neo_hello] Hello from Rust on Genode!
[init -> neo_hello] find_port: not provided (as expected)
[init -> neo_dos_mini] 1.Genode:> CALC (2+3)*4
[init -> neo_dos_mini] 20
[init -> neo_dos_mini] polakorizacija: Optimizacija posle koje ništa nije brže, ali su svi mirniji.
[init -> neo_echo_client] echo client: 100 of 100 answers right
[init -> neo_echo_server] echo server: answered 100 messages
```

## Next

A Terminal session for typed input (Neo DOS mini at the keyboard), a
signal from `neo_ports` in place of polling, shared memory as Genode
dataspaces, then the display service as a GUI-session client, and the
first boot on the owner's WRX80 (Genode's own drivers for USB, NVMe,
AHCI, network and HD Audio; Fortress gets no new ones).
