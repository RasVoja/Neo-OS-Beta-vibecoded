#!/bin/sh
# Runs the Genode trial (decision 0001; the owner chose Genode on
# 11 December 2026): builds the neo-rt programs in genode/, then boots
# Genode under QEMU:
#   neo_hello      alone, on seL4 and on NOVA
#   neo_dos_mini   the first Neo program, on seL4 and on NOVA
#   neo_echo       two programs talking through ports, on NOVA
#                  (Genode 26.02's hpet timer does not build for seL4 from
#                  a build directory; NOVA has its own timer)
#
# Needs a Genode tree (26.02, the last release on GitHub; newer ones are on
# Codeberg) with the ports sel4 sel4_tools grub2 nova prepared and an
# x86_64 build directory whose etc/build.conf has
#   REPOSITORIES += <this repository>/genode/repos/neo
# scripts/setup-genode.sh makes all of that.
#
# Usage: GENODE_DIR=/path/to/genode scripts/test-genode-x86_64.sh
set -e
: "${GENODE_DIR:?set GENODE_DIR to a Genode tree (scripts/setup-genode.sh)}"
here=$(cd "$(dirname "$0")/.." && pwd)
(cd "$here/genode" && cargo build --release)
cd "$GENODE_DIR/build/x86_64"
for kernel in sel4 nova; do
	make run/neo_hello KERNEL=$kernel BOARD=pc
	make run/neo_dos_mini KERNEL=$kernel BOARD=pc
done
make run/neo_echo KERNEL=nova BOARD=pc
echo "Genode trial: OK"
