#!/bin/sh
# Makes a disk like a Windows PC's for the Installer's tests (steps 674 to 683):
#   scripts/make-test-windows-disk.sh <file>
# 20 GiB, sparse, GPT with both copies: EFI 40 MiB (FAT32, with a stand-in
# \EFI\Microsoft\Boot\bootmgfw.efi), MSR 16 MiB, "C:" 64 MiB, then free space.
# Needs mkfs.fat (dosfstools), mtools and python3.
set -e
d=$(mktemp -d)
echo hello > $d/hello.txt
truncate -s 40M $d/esp.img
mkfs.fat -F 32 -n EFI $d/esp.img >/dev/null
mmd -i $d/esp.img ::/EFI ::/EFI/Microsoft ::/EFI/Microsoft/Boot ::/EFI/Boot
mcopy -i $d/esp.img $d/hello.txt ::/EFI/Microsoft/Boot/bootmgfw.efi
truncate -s 64M $d/ntfs.img
python3 - "$1" $d/esp.img $d/ntfs.img <<'PY'
import struct, sys, uuid, zlib
out, esp, ntfs = sys.argv[1:4]
size, sec = 20 << 30, 512
g = lambda s: uuid.UUID(s).bytes_le
parts = [("C12A7328-F81F-11D2-BA4B-00A0C93EC93B", open(esp, "rb").read()),
         ("E3C9E316-0B5C-4DB8-817D-F92DF00215AE", bytes(16 << 20)),
         ("EBD0A0A2-B9E5-4433-87C0-68B6B72699C7", open(ntfs, "rb").read())]
entries, start, placed = b"", 2048, []
for t, d in parts:
    n = len(d) // sec
    entries += g(t) + uuid.uuid4().bytes_le + struct.pack("<QQQ", start, start + n - 1, 0) + bytes(72)
    placed.append((start, d))
    start += n
entries = entries.ljust(128 * 128, b"\0")
last = size // sec - 1
def hdr(my, alt, ent):
    h = bytearray(struct.pack("<8sIIIIQQQQ16sQIII", b"EFI PART", 0x10000, 92, 0, 0, my, alt, 34, last - 33,
                            b"\x11"*16, ent, 128, 128, zlib.crc32(entries)))
    struct.pack_into("<I", h, 16, zlib.crc32(bytes(h)))
    return bytes(h)
mbr = bytearray(512)
mbr[446:462] = struct.pack("<B3sB3sII", 0, b"\0\2\0", 0xEE, b"\xff\xff\xff", 1, 0xFFFFFFFF)
mbr[510:512] = b"\x55\xaa"
with open(out, "wb") as o:
    o.truncate(size)
    o.write(mbr)
    o.seek(sec); o.write(hdr(1, last, 2))
    o.seek(2 * sec); o.write(entries)
    o.seek((last - 32) * sec); o.write(entries)
    o.seek(last * sec); o.write(hdr(last, 1, last - 32))
    for s, d in placed:
        o.seek(s * sec); o.write(d)
PY
rm -rf $d
