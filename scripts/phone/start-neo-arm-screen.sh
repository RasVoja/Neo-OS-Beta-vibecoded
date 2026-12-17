#!/bin/sh
# The same, with the desk on a screen (ramfb) you can watch over VNC:
# connect a VNC viewer (on the phone: e.g. AVNC from F-Droid) to
# 127.0.0.1:5901. Typing stays in this terminal (serial console).
cd "$(dirname "$0")"
[ -f disk-work.img ] || cp disk-aarch64.img disk-work.img
exec qemu-system-aarch64 -machine virt -cpu cortex-a72 -m 512M -serial mon:stdio -vnc 127.0.0.1:1 -no-reboot -semihosting \
    -device ramfb \
    -kernel fortress-aarch64.img -initrd bootfs-aarch64.tar \
    -drive file=disk-work.img,format=raw,if=none,id=d0 -device virtio-blk-device,drive=d0 \
    -append neo.shell
