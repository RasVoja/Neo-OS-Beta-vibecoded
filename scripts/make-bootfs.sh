#!/bin/sh
# Builds the boot image (a ustar archive) for one architecture:
#   scripts/make-bootfs.sh x86_64|aarch64 [disk]
# It holds the user programs under bin/ and is passed to QEMU with -initrd.
# With "disk", it builds the same archive as a disk image for DH0: instead,
# with its own README and 4 MiB of room for files written later. Prints
# the path of the image.
set -e
cd "$(dirname "$0")/.."
arch=${1:?usage: make-bootfs.sh x86_64|aarch64 [disk]}
kind=${2:-boot}
triple="$arch-unknown-none"
root=$(pwd)
(cd user && cargo build --release --quiet --target "$triple" --target-dir "$root/target/user")
stage="$root/target/$kind-$arch"
rm -rf "$stage"
mkdir -p "$stage/bin"
for prog in hello-rust crash runner neodos display hello-window terminal arena22; do
    cp "$root/target/user/$triple/release/$prog" "$stage/bin/"
done
if [ "$arch" = x86_64 ]; then
    for prog in console hello-console keyboard bluetooth; do
        cp "$root/target/user/$triple/release/$prog" "$stage/bin/"
    done
fi
# The AmigaOS-like layout of the system volume (step 655): s/ (S:), l/
# (L:), libs/ (LIBS:), devs/ (DEVS:), prefs/, tools/, expansion/, fonts/
# (FONTS:, step 1398); bin/ is C:.
layout="s l libs devs prefs tools expansion fonts"
if [ "$kind" = boot ]; then
    cp -r "$root"/system/* "$stage/"
    # The document filters (step 1667): programs beside their *.format.
    for f in rtf olddocs; do
        cp "$root/target/user/$triple/release/$f" "$stage/libs/filters/$f.filter"
    done
    # The speed budget (step 919), read by SPEED BUDGET as BOOT:s/speed-budget.
    cp "$root/scripts/speed-budget.txt" "$stage/s/speed-budget"
    # The tester's task lists (step 691c) packed as raw deflate (.z): the
    # whole Word list is 190 KiB as text, about a fifth of it packed, and
    # BOOT: stays under the Zen limit (round 19). TESTER unpacks them.
    for t in "$stage"/tools/tester/tasks-*.txt; do
        [ -f "$t" ] || continue
        python3 -I -c 'import sys,zlib; c=zlib.compressobj(9,zlib.DEFLATED,-15); d=open(sys.argv[1],"rb").read(); open(sys.argv[1][:-4]+".z","wb").write(c.compress(d)+c.flush())' "$t"
        rm "$t"
    done
    # The English synonyms (step 1664), packed as the programs are: a
    # 4-byte length, then raw LZMA.
    python3 -I - "$stage/tools/thesaurus/en" <<'PY'
import lzma, struct, sys
d = open(sys.argv[1] + ".txt", "rb").read()
how = {"id": lzma.FILTER_LZMA1, "preset": 9 | lzma.PRESET_EXTREME, "dict_size": 1 << 23, "lc": 3, "lp": 0, "pb": 2}
open(sys.argv[1] + ".z", "wb").write(struct.pack("<I", len(d)) + lzma.compress(d, format=lzma.FORMAT_RAW, filters=[how]))
PY
    rm "$stage/tools/thesaurus/en.txt"
    # Neo's own small Knowledge Library (step 748): the program manual as
    # a ZIM file, read with KNOW BOOT:tools/neo-znanje.zim.
    python3 -I "$root/scripts/make-zim.py" "$stage/tools/neo-znanje.zim" "$root/docs/PROGRAMS.md" "$root/docs/PROGRAMS.sr.md"
fi
# LIBSTAT (step 861): every library-shaped crate, its version, the
# programs in bin/ that carry a copy of it, and the size of its code, so
# Neo DOS LIBSTAT can say what sharing would save (measured, not assumed).
if [ "$kind" = boot ]; then
    {
        echo "# name|version|programs|code bytes (scripts/make-bootfs.sh, step 861)"
        for lib in neo-rt neo-gfx neo-keys neo-ring neo-guide neo-dos neo-hw neo-look neo-locale neo-lux neo-basic neo-wave neo-disc neo-zip neo-office neo-jpeg neo-png neo-print neo-zim neo-font neo-ui neo-trophy neo-arena22 neo-25dgui neo-3dgui neo-3dsound neo-sound neo-net neo-studio neo-page neo-chart neo-assist; do
            ver=$(sed -n 's/^version = "\(.*\)"/\1/p' "user/$lib/Cargo.toml" | head -n 1)
            users=""
            for prog in $(ls "$stage/bin"); do
                if grep -q "^$lib *=" "user/$prog/Cargo.toml" 2>/dev/null; then
                    users="${users:+$users,}$prog"
                fi
            done
            name=$(echo "$lib" | tr - _)
            rlib="$root/target/user/$triple/release/lib$name.rlib"
            [ -f "$rlib" ] || rlib=$(ls "$root/target/user/$triple/release/deps/lib$name"-*.rlib 2>/dev/null | head -n 1)
            code=0
            if [ -n "$rlib" ] && command -v size >/dev/null 2>&1; then
                code=$(size -t "$rlib" 2>/dev/null | awk 'END { print $1 + 0 }')
            fi
            echo "$lib|$ver|$users|$code"
        done
    } >"$stage/libs/LIBSTAT.list"
fi
if [ "$kind" = disk ]; then
    echo "Neo Boing Platinum OS disk DH0: ($arch)" > "$stage/README"
    image="$root/target/disk-$arch.img"
else
    echo "Neo Boing Platinum OS boot image ($arch)" > "$stage/README"
    image="$root/target/bootfs-$arch.tar"
fi
# The system volume's list of SHA-256 sums (step 342): Fortress checks
# BOOT: against it at start, SYSCHECK on demand.
# The disk (DH0:) is the user's volume and has no such list.
if [ "$kind" = disk ]; then
    tar --format=ustar --owner=0 --group=0 --numeric-owner -cf "$image" -C "$stage" README bin
else
    # shellcheck disable=SC2086
    (cd "$stage" && find README bin $layout -type f | sort | xargs sha256sum >SYSTEM.sha256)
    # Neo Zen (step 401): the programs go into BOOT: packed
    # (bin/<name>.z: a 4-byte length, then raw LZMA). Fortress shows
    # them under their own names and unpacks them on first use; the sums
    # above are of the unpacked files, so SYSCHECK sees no change.
    for big in $(ls "$stage/bin"); do
        python3 -I - "$stage/bin/$big" <<'PY'
import lzma, struct, sys
p = sys.argv[1]
d = open(p, "rb").read()
how = {"id": lzma.FILTER_LZMA1, "preset": 9 | lzma.PRESET_EXTREME, "dict_size": 1 << 23, "lc": 3, "lp": 0, "pb": 2}
open(p + ".z", "wb").write(struct.pack("<I", len(d)) + lzma.compress(d, format=lzma.FORMAT_RAW, filters=[how]))
PY
        rm "$stage/bin/$big"
    done
    # Everything else of some size the same way, as <name>.lz (round 119):
    # fonts, filters, licences, the small library. Programs see these under
    # their own names, unpacked when first read.
    python3 -I - "$stage" $layout <<'PY'
import lzma, os, struct, sys
how = {"id": lzma.FILTER_LZMA1, "preset": 9 | lzma.PRESET_EXTREME, "dict_size": 1 << 23, "lc": 3, "lp": 0, "pb": 2}
for folder in sys.argv[2:]:
    for at, _, files in os.walk(os.path.join(sys.argv[1], folder)):
        for p in (os.path.join(at, f) for f in files):
            d = open(p, "rb").read()
            if len(d) < 4096 or p.endswith(".z"):
                continue
            z = struct.pack("<I", len(d)) + lzma.compress(d, format=lzma.FORMAT_RAW, filters=[how])
            if len(z) < len(d) * 9 // 10:
                open(p + ".lz", "wb").write(z)
                os.remove(p)
PY
    # shellcheck disable=SC2086
    tar --format=ustar --owner=0 --group=0 --numeric-owner -cf "$image" -C "$stage" README SYSTEM.sha256 bin $layout
fi
# The disk has room for new files: they are appended after the archive.
# 16 MiB (8 until round 114): the programs alone fill half of 4 MiB now, and the test
# writes sounds and a disc image after them.
[ "$kind" = disk ] && truncate -s 16M "$image"
true
echo "$image"
