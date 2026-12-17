#!/usr/bin/env bash
# Update file for an installed Neo (step 690): neo-update.tar with the boot
# files and SHA256SUMS. Copy it to a FAT32 or exFAT stick, start the
# installed Neo, then:  INSTALL UPDATE NVME FROM USB0:neo-update.tar
# (MOUNT shows the stick). Only \EFI\neo\ changes; DH0: stays.
#
#   scripts/make-update-package.sh <out.tar>              after make-usb-image.sh (Secure Boot off)
#   scripts/make-update-package.sh <out.tar> secureboot   after make-secureboot-image.sh
#                                                         (the signed loader, the shim, the key)
#   NEO_UPDATE_BASE=<old neo-update.tar or folder> scripts/make-update-package.sh <out-delta.tar> [secureboot]
#                                                         a differential file (step 280): a changed file
#                                                         travels as <name>.delta when that is smaller
#                                                         than 80 % of it; it applies only to that version
# What is new (step 279, Renewal): scripts/renewal/NEWS.sr and NEWS.en go in.
set -euo pipefail
cd "$(dirname "$0")/.."
out=${1:?usage: make-update-package.sh <out.tar> [secureboot]}
kind=${2:-plain}
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
cp target/x86_64-unknown-none/release/fortress "$dir/fortress"
if [ "$kind" = secureboot ]; then
    keys=${NEO_SB_KEY_DIR:?NEO_SB_KEY_DIR: the folder with neo-sb.der}
    cp target/secureboot-x86_64/grubx64.efi "$dir/grubx64.efi"
    cp /usr/lib/shim/shimx64.efi.signed "$dir/shimx64.efi"
    cp /usr/lib/shim/mmx64.efi "$dir/mmx64.efi"
    cp "$keys/neo-sb.der" "$dir/neo-secure-boot.der"
    # The very files on the Secure Boot image (make-bootfs.sh is not byte
    # for byte the same twice, and the signed loader carries their sums).
    img=target/neo-lite-x86_64-secureboot.img
    mcopy -o -i "$img@@1048576" ::/boot/bootfs.tar "$dir/bootfs-sb.tar"
    mcopy -o -i "$img@@1048576" ::/boot/fortress "$dir/fortress"
    mcopy -o -i "$img@@1048576" ::/EFI/BOOT/grubx64.efi "$dir/grubx64.efi"
    mv "$dir/bootfs-sb.tar" "$dir/bootfs-sb"
    bootfs="$dir/bootfs-sb"
else
    cp target/usb-x86_64/boot/install/grubx64.efi "$dir/grubx64.efi"
    bootfs=target/usb-x86_64/boot/bootfs.tar
fi
cp "${bootfs:?run make-usb-image.sh first}" "$dir/bootfs.tar"
rm -f "$dir/bootfs-sb"
# The loader must carry the sums of this Fortress and boot image (step 657).
for f in fortress bootfs.tar; do
    sum=$(sha256sum "$dir/$f" | cut -d' ' -f1)
    python3 -c 'import sys; d=open(sys.argv[1],"rb").read(); sys.exit(0 if bytes.fromhex(sys.argv[2]) in d else 1)' "$dir/grubx64.efi" "$sum" \
        || { echo "the loader was not built with this $f: build again" >&2; exit 1; }
done
commit=$(git rev-parse --short HEAD)
cp scripts/renewal/NEWS.sr scripts/renewal/NEWS.en "$dir/" 2>/dev/null || true
(cd "$dir" && sha256sum -- grubx64.efi fortress bootfs.tar) > "$dir/TARGETSUMS"
delta=""
if [ -n "${NEO_UPDATE_BASE:-}" ]; then
    base=$(mktemp -d)
    trap 'rm -rf "$dir" "$base"' EXIT
    if [ -d "$NEO_UPDATE_BASE" ]; then cp "$NEO_UPDATE_BASE"/* "$base/"; else tar -C "$base" -xf "$NEO_UPDATE_BASE"; fi
    for f in grubx64.efi fortress bootfs.tar; do
        [ -f "$base/$f" ] || continue
        cmp -s "$base/$f" "$dir/$f" && { rm "$dir/$f"; continue; }
        set -- $(python3 -I scripts/make-delta.py "$base/$f" "$dir/$f" "$dir/$f.delta")
        if [ "$1" -lt $(( $2 * 8 / 10 )) ]; then
            echo "$f: $(( $1 / 1024 )) KiB delta instead of $(( $2 / 1024 )) KiB" >&2
            rm "$dir/$f"
        else
            rm "$dir/$f.delta"
        fi
    done
    # A file that did not change is not carried at all; the kernel builds
    # the set from the installed files and checks the loader's sums.
    for f in grubx64.efi fortress bootfs.tar; do
        if [ ! -f "$dir/$f" ] && [ ! -f "$dir/$f.delta" ]; then
            python3 -I scripts/make-delta.py "$base/$f" "$base/$f" "$dir/$f.delta" >/dev/null
        fi
    done
    delta=", differential"
fi
echo "Neo update $commit $(date -u +%Y-%m-%d) ($kind$delta)" > "$dir/VERSION"
(cd "$dir" && sha256sum -- $(ls | grep -v '^VERSION$\|^TARGETSUMS$') > SHA256SUMS)
# The sums of the whole files a delta builds.
cat "$dir/TARGETSUMS" >> "$dir/SHA256SUMS"
rm "$dir/TARGETSUMS"
files=$(cd "$dir" && ls)
tar --format=ustar --owner=0 --group=0 -C "$dir" -cf "$out" $files
echo "$out: $(du -k "$out" | cut -f1) KiB, $(cat "$dir/VERSION")"
