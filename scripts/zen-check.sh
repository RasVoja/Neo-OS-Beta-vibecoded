#!/bin/sh
# Neo Zen checks for developers (step 391, docs/NEO-ZEN.md): how big the
# base system is, how long QEMU takes from the kernel's first line to the
# Neo DOS prompt, and how much memory is in use at the desk. Fails when a
# size grows past its limit in scripts/zen-limits.txt; the time and the
# memory are reported (QEMU's speed differs from runner to runner).
#   scripts/zen-check.sh          check and report
# Inspired by: Neo Zen line 2, "Small is a feature" (docs/NEO-ZEN.md);
# bloaty and size budgets in browser builds (2010s).
set -e
cd "$(dirname "$0")/.."
cargo build --release --quiet
bootfs=$(./scripts/make-bootfs.sh x86_64)
kernel=target/x86_64-unknown-none/release/fortress
limit() { grep "^$1 " scripts/zen-limits.txt | cut -d' ' -f2; }
kb() { echo $(( ($(wc -c <"$1") + 1023) / 1024 )); }
k=$(kb "$kernel"); b=$(kb "$bootfs")
fail=0
check() { # name, value, limit
    if [ "$2" -gt "$3" ]; then echo "ZEN CHECK: $1 is $2 KiB, over its limit of $3 KiB"; fail=1
    else echo "Zen: $1 $2 KiB (limit $3 KiB)"; fi
}
check "kernel (Fortress)" "$k" "$(limit kernel)"
check "boot image (BOOT:)" "$b" "$(limit bootfs)"
disk=$(mktemp); truncate -s 64M "$disk"
log=$(mktemp)
(sleep 1; printf 'mem\rendcli\r') | timeout 40 qemu-system-x86_64 -machine q35 -m 512M -display none \
    -serial stdio -no-reboot -device isa-debug-exit,iobase=0xf4,iosize=0x04 \
    -drive file="$disk",format=raw,if=none,id=d0 -device virtio-blk-pci,drive=d0,disable-modern=on \
    -kernel "$kernel" -initrd "$bootfs" -append neo.shell >"$log" 2>&1 || true
ms=$(grep -o "Neo DOS start after [0-9]* ms" "$log" | head -1 | grep -o "[0-9][0-9]*")
[ -n "$ms" ] && echo "Zen: kernel to desk ${ms} ms in QEMU (reported, not checked)"
grep -m1 "^RAM " "$log" | sed 's/^/Zen: memory at the desk: /' || true
rm -f "$disk" "$log"
[ "$fail" -eq 0 ] && echo "ZEN CHECK PASSED"
exit "$fail"
