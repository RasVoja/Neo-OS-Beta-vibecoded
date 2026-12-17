#!/bin/sh
# Neo Boing Platinum OS Lite on ARM (aarch64) in QEMU: Termux on an Android
# phone, or Linux/macOS (step 873). Neo DOS answers in this terminal
# (serial console). Nothing is written to the phone's system.
#   Termux:  pkg install qemu-system-aarch64-headless
# Leave QEMU: type ENDCLI in Neo DOS, or press Ctrl+A then X.
# What Neo says is also kept in neo-arm-report.txt: send that file back.
cd "$(dirname "$0")"
if ! command -v qemu-system-aarch64 >/dev/null 2>&1; then
    echo "qemu-system-aarch64 is missing. Termux: pkg install qemu-system-aarch64-headless"
    exit 1
fi
if command -v sha256sum >/dev/null 2>&1 && ! sha256sum -c SHA256SUMS >/dev/null 2>&1; then
    echo "SHA256SUMS does not match: download the package again."
    exit 1
fi
[ -f disk-work.img ] || cp disk-aarch64.img disk-work.img
{
    echo "# Neo ARM report, $(date -u '+%Y-%m-%d %H:%M UTC')"
    echo "# Device: $(getprop ro.product.manufacturer 2>/dev/null) $(getprop ro.product.model 2>/dev/null) $(uname -m)"
    echo "# Android: $(getprop ro.build.version.release 2>/dev/null)  QEMU: $(qemu-system-aarch64 --version | head -1)"
} > neo-arm-report.txt
qemu-system-aarch64 -machine virt -cpu cortex-a72 -m 512M -nographic -no-reboot -semihosting \
    -kernel fortress-aarch64.img -initrd bootfs-aarch64.tar \
    -drive file=disk-work.img,format=raw,if=none,id=d0 -device virtio-blk-device,drive=d0 \
    -append neo.shell 2>&1 | tee -a neo-arm-report.txt
echo "Report: $(pwd)/neo-arm-report.txt"
