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
for prog in hello-rust crash runner neodos display hello-window terminal; do
    cp "$root/target/user/$triple/release/$prog" "$stage/bin/"
done
if [ "$arch" = x86_64 ]; then
    for prog in console hello-console keyboard; do
        cp "$root/target/user/$triple/release/$prog" "$stage/bin/"
    done
fi
# The AmigaOS-like layout of the system volume (step 655): s/ (S:), l/
# (L:), libs/ (LIBS:), devs/ (DEVS:), prefs/, tools/, expansion/; bin/ is C:.
layout="s l libs devs prefs tools expansion"
if [ "$kind" = boot ]; then
    cp -r "$root"/system/* "$stage/"
fi
if [ "$kind" = disk ]; then
    echo "Neo Boing Platinum OS Lite disk DH0: ($arch)" > "$stage/README"
    image="$root/target/disk-$arch.img"
else
    echo "Neo Boing Platinum OS Lite boot image ($arch)" > "$stage/README"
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
    # shellcheck disable=SC2086
    tar --format=ustar --owner=0 --group=0 --numeric-owner -cf "$image" -C "$stage" README SYSTEM.sha256 bin $layout
fi
# The disk has room for new files: they are appended after the archive.
[ "$kind" = disk ] && truncate -s 4M "$image"
true
echo "$image"
