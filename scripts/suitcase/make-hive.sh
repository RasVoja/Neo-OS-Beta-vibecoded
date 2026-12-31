#!/bin/sh
# Makes user/neo-suitcase/test/ntuser.dat: a small Windows registry file of
# a pretend person, for the test of neo-suitcase. An empty file is written
# here; the keys are put in by hivexregedit (libhivex-bin,
# libwin-hivex-perl), another program than ours, so the test compares two
# readers of the format.
set -eu
out="$1"
python3 - "$out" <<'PY'
import struct, sys
head = bytearray(4096)
struct.pack_into("<4sIIQIIIIII", head, 0, b"regf", 1, 1, 0, 1, 3, 0, 1, 32, 4096)
struct.pack_into("<I", head, 44, 1)
x = 0
for i in range(0, 508, 4):
    x ^= struct.unpack_from("<I", head, i)[0]
struct.pack_into("<I", head, 508, x)
name = b"ROOT"
nk = struct.pack("<2sHQIIIIIIIIIIIIIIIHH", b"nk", 0x2C, 0, 0, 0xFFFFFFFF, 0, 0, 0xFFFFFFFF, 0xFFFFFFFF, 0, 0xFFFFFFFF, 0x80, 0xFFFFFFFF, 0, 0, 0, 0, 0, len(name), 0) + name
sk = struct.pack("<2sHIIII", b"sk", 0, 0x80, 0x80, 1, 20) + struct.pack("<BBHIIII", 1, 0, 0x8000, 0, 0, 0, 0)
bin_ = bytearray(4096)
struct.pack_into("<4sIIQQI", bin_, 0, b"hbin", 0, 4096, 0, 0, 0)
struct.pack_into("<i", bin_, 32, -96); bin_[36:36 + len(nk)] = nk
struct.pack_into("<i", bin_, 128, -64); bin_[132:132 + len(sk)] = sk
struct.pack_into("<i", bin_, 192, 4096 - 192)
open(sys.argv[1], "wb").write(head + bin_)
PY
hivexregedit --merge --prefix 'HKCU' --encoding UTF-8 "$out" "$(dirname "$0")/person.reg"
