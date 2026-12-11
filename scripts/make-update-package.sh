#!/usr/bin/env bash
# Update file for an installed Neo (step 690): neo-update.tar with the boot
# files and SHA256SUMS. Copy it to a FAT32 or exFAT stick, start the
# installed Neo, then:  INSTALL UPDATE NVME FROM USB0:neo-update.tar
# (MOUNT shows the stick). Only \EFI\neo\ changes; DH0: stays.
#
#   scripts/make-update-package.sh <out.tar>              after make-usb-image.sh (Secure Boot off)
#   scripts/make-update-package.sh <out.tar> secureboot   after make-secureboot-image.sh
#                                                         (the signed loader, the shim, the key)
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
echo "Neo update $commit $(date -u +%Y-%m-%d) ($kind)" > "$dir/VERSION"
(cd "$dir" && sha256sum -- * | grep -v ' VERSION$' > SHA256SUMS)
files=$(cd "$dir" && ls)
tar --format=ustar --owner=0 --group=0 -C "$dir" -cf "$out" $files
echo "$out: $(du -k "$out" | cut -f1) KiB, $(cat "$dir/VERSION")"
