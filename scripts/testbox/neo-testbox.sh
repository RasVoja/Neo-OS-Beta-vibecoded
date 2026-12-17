#!/bin/sh
# Neo test box (step 811): Neo Boing Platinum OS in a QEMU window on Linux
# or macOS, in two minutes. Put the ISO next to this script (any
# NBPOS-*.iso or neo-boing-platinum-os-lite-x86_64.iso) and run:
#   sh neo-testbox.sh            the desk, 4 GB of memory, 4 cores
# A disk file (neo-testbox-disk.img, 2 GB) keeps DH0: between runs, so
# settings and files stay. Nothing is sent anywhere. NEO_TESTBOX_EXTRA adds
# QEMU options (for example "-display none -serial stdio" for a check).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
iso=$(ls "$here"/NBPOS-*.iso 2>/dev/null | tail -n 1 || true)
[ -n "$iso" ] || iso="$here/neo-boing-platinum-os-lite-x86_64.iso"
[ -f "$iso" ] || { echo "No Neo ISO next to this script: put NBPOS-...iso here."; exit 1; }
qemu=$(command -v qemu-system-x86_64 || true)
if [ -z "$qemu" ]; then
    echo "QEMU is not installed."
    echo "  Linux (Debian, Ubuntu): sudo apt install qemu-system-x86 ovmf"
    echo "  Fedora: sudo dnf install qemu-system-x86 edk2-ovmf"
    echo "  macOS (Homebrew): brew install qemu"
    exit 1
fi
# UEFI firmware: the usual places on Linux and in Homebrew.
fw=""
for f in /usr/share/OVMF/OVMF_CODE_4M.fd /usr/share/OVMF/OVMF_CODE.fd /usr/share/edk2/ovmf/OVMF_CODE.fd \
    /usr/share/qemu/edk2-x86_64-code.fd /opt/homebrew/share/qemu/edk2-x86_64-code.fd \
    /usr/local/share/qemu/edk2-x86_64-code.fd; do
    [ -f "$f" ] && { fw=$f; break; }
done
# Speed: KVM on Linux, HVF on an Intel Mac; else plain emulation (slower).
accel="-accel tcg"
if [ -w /dev/kvm ] 2>/dev/null; then
    accel="-accel kvm -cpu host"
elif [ "$(uname -s)" = Darwin ] && [ "$(uname -m)" = x86_64 ]; then
    accel="-accel hvf -cpu host"
fi
disk="$here/neo-testbox-disk.img"
[ -f "$disk" ] || { dd if=/dev/zero of="$disk" bs=1048576 count=0 seek=2048 2>/dev/null; }
echo "Neo test box: $(basename "$iso")"
echo "  firmware: ${fw:-BIOS (no UEFI firmware found)}; speed: $accel"
# shellcheck disable=SC2086
exec "$qemu" -machine q35 -m 4G -smp 4 $accel \
    ${fw:+-drive if=pflash,format=raw,readonly=on,file=$fw} \
    -cdrom "$iso" -boot d \
    -drive file="$disk",if=none,id=dh0,format=raw -device nvme,drive=dh0,serial=neo-testbox \
    -device qemu-xhci -device usb-tablet -device usb-kbd \
    -device intel-hda -device hda-duplex \
    -netdev user,id=n0 -device e1000e,netdev=n0 \
    -name "Neo test box" ${NEO_TESTBOX_EXTRA:-}
