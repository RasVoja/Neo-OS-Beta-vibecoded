#!/bin/sh
# Gets Genode and its tool chain for the trial (scripts/test-genode-x86_64.sh)
# on Ubuntu 24.04: the Genode tree, the tool chain 25.05 (from Genode's own
# GitHub release), the seL4, NOVA and GRUB ports, and an x86_64 build
# directory that knows genode/repos/neo.
#
# Usage: scripts/setup-genode.sh [GENODE_DIR] [GENODE_REF] [GENODE_URL]
#   GENODE_DIR  where to put Genode (default: ../genode beside this tree)
#   GENODE_REF  the release tag (default 26.02)
#   GENODE_URL  default https://github.com/genodelabs/genode; releases after
#               26.02 are only on https://codeberg.org/genodelabs/genode
set -e
here=$(cd "$(dirname "$0")/.." && pwd)
dir=${1:-$here/../genode}
ref=${2:-26.02}
url=${3:-https://github.com/genodelabs/genode}
tc=25.05

sudo apt-get install -y qemu-system-x86 xorriso expect tclsh libxml2-utils \
	cpio gawk bison flex python3-future python3-pyelftools python3-ply \
	python3-jinja2 python3-six python3-yaml python3-lxml python3-jsonschema \
	python-is-python3 python3-pip cmake ninja-build mtools \
	libfl2 libmpfr6 libmpc3 libgmp10 libexpat1 libpython3.12 libqt5core5t64 >/dev/null

if [ ! -x /usr/local/genode/tool/$tc/bin/genode-x86-g++ ]; then
	curl -sSL -o /tmp/genode-toolchain.tar.xz \
		https://github.com/genodelabs/genode/releases/download/$tc/genode-toolchain-$tc-ubuntu-24.04.tar.xz
	sudo tar -xJf /tmp/genode-toolchain.tar.xz -C /
fi

# seL4's port wants pyfdt, which pip cannot build on Python 3.12: copy it.
if ! python3 -c 'import pyfdt' 2>/dev/null; then
	pip download --no-deps --no-binary :all: pyfdt -q -d /tmp/pyfdt
	(cd /tmp/pyfdt && tar xzf pyfdt-*.tar.gz)
	sudo cp -r /tmp/pyfdt/pyfdt-*/pyfdt "$(python3 -c 'import site; print(site.getsitepackages()[0])')/"
fi

[ -d "$dir" ] || git clone --depth 1 --branch "$ref" "$url" "$dir"
cd "$dir"
./tool/ports/prepare_port sel4 sel4_tools grub2 nova
if [ ! -d build/x86_64 ]; then
	./tool/create_builddir x86_64
	sed -i 's/^#MAKE += -j4/MAKE += -j4/; s/^QEMU_OPT += -display sdl/#QEMU_OPT += -display sdl/' build/x86_64/etc/build.conf
	echo "REPOSITORIES += $here/genode/repos/neo" >> build/x86_64/etc/build.conf
fi
echo "Genode $ref ready in $dir"
