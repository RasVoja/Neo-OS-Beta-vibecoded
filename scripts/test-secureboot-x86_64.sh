#!/bin/sh
# Boot test of the Secure Boot image (scripts/make-secureboot-image.sh): OVMF
# with Secure Boot on and Microsoft's keys, the image's own key enrolled as a
# MOK; the shim must start our loader, and Fortress's boot self-test must
# pass (exit status 33). A second boot without the key enrolled must NOT start
# Fortress (the shim's MOK manager comes up instead).
# Needs, besides QEMU: ovmf, shim-signed, sbsigntool, mtools, openssl and
# `pip install virt-firmware`.
set -e
cd "$(dirname "$0")/.."
image=$(./scripts/make-secureboot-image.sh neo.test | tail -1)
log=$(mktemp)
vars=$(mktemp)
trap 'rm -f "$log" "$vars"' EXIT
ovmf=/usr/share/OVMF
fail() { echo "SECURE BOOT TEST FAILED: $1"; exit 1; }

run() { # $1 = seconds, rest = more options
    secs=$1
    shift
    set +e
    timeout "$secs" qemu-system-x86_64 -machine q35,smm=on -global driver=cfi.pflash01,property=secure,value=on \
        -m 512M -display none -serial file:"$log" -no-reboot \
        -device isa-debug-exit,iobase=0xf4,iosize=0x04 -device qemu-xhci -device usb-kbd \
        -drive if=pflash,format=raw,unit=0,readonly=on,file=$ovmf/OVMF_CODE_4M.secboot.fd \
        -drive if=pflash,format=raw,unit=1,file="$vars" -drive format=raw,file="$image" "$@" >/dev/null 2>&1
    status=$?
    set -e
}

# The key enrolled as a MOK: Fortress starts and the self-test passes.
virt-fw-vars -i $ovmf/OVMF_VARS_4M.ms.fd -o "$vars" --add-mok 11111111-2222-3333-4444-555555555555 \
    "${NEO_SB_KEY_DIR:-target/secure-boot}/neo-sb.crt" >/dev/null 2>&1
run 120
echo "--- Secure Boot on, key enrolled (exit $status)"
grep -a "Multiboot2\|Usable RAM\|Boot image\|Screen:\|Self-test: display" "$log" || true
[ "$status" -eq 33 ] || fail "key enrolled: exit status $status, expected 33"
grep -aq "Booted by a Multiboot2 loader." "$log" || fail "not booted through Multiboot2 information"
grep -aq "Self-test: display service ok" "$log" || fail "the desk was not drawn"
grep -aq "Boot image at" "$log" || fail "boot image not found"
# Step 657: the loader checked Fortress and the boot image, and Fortress says so.
grep -a "Secure Boot: \|matches its SHA-256" "$log" || true
grep -aq "Secure Boot: on; shim, loader, Fortress and BOOT: all checked." "$log" || fail "the chain of trust line is missing"

# Step 657: a boot image changed after signing must not start.
virt-fw-vars -i $ovmf/OVMF_VARS_4M.ms.fd -o "$vars" --add-mok 11111111-2222-3333-4444-555555555555 \
    "${NEO_SB_KEY_DIR:-target/secure-boot}/neo-sb.crt" >/dev/null 2>&1
bad=$(mktemp)
cp "$image" "$bad"
tampered=$(mktemp)
mcopy -i "$bad@@1048576" ::/boot/bootfs.tar "$tampered"
printf 'changed' | dd of="$tampered" bs=1 seek=100 conv=notrunc 2>/dev/null
mcopy -o -i "$bad@@1048576" "$tampered" ::/boot/bootfs.tar
good_image=$image
image=$bad
run 40
image=$good_image
rm -f "$bad" "$tampered"
echo "--- Secure Boot on, boot image changed after signing (exit $status)"
grep -a "does NOT match" "$log" || true
grep -aq "Booted by a Multiboot2" "$log" && fail "Fortress started from a changed boot image"
grep -aq "boot/bootfs.tar does NOT match" "$log" || fail "the loader did not say the boot image was changed"

# The key not enrolled: Fortress must not start.
cp $ovmf/OVMF_VARS_4M.ms.fd "$vars"
run 25
echo "--- Secure Boot on, key not enrolled (exit $status)"
grep -aq "Booted by a Multiboot2" "$log" && fail "Fortress started without the key enrolled"

# Steps 674 to 678 (11 December 2026): installed from the Secure Boot image
# onto an NVMe disk like a Windows PC's, Neo starts from that disk with
# Secure Boot on: the firmware's new entry starts the shim in \EFI\neo\,
# the shim the signed loader, the loader the checked Fortress, and DH0: is
# the Neo partition.
image=$(./scripts/make-secureboot-image.sh neo.shell | tail -1)
disk=$(mktemp)
trap 'rm -f "$log" "$vars" "$disk"' EXIT
./scripts/make-test-windows-disk.sh "$disk"
virt-fw-vars -i $ovmf/OVMF_VARS_4M.ms.fd -o "$vars" --add-mok 11111111-2222-3333-4444-555555555555 \
    "${NEO_SB_KEY_DIR:-target/secure-boot}/neo-sb.crt" >/dev/null 2>&1
typed() { # $1 = lines typed (\r between), rest = QEMU options
    keys=$1
    shift
    set +e
    (sleep 15; printf "$keys"; sleep 30; printf 'endcli\r') | timeout 150 qemu-system-x86_64 -machine q35,smm=on \
        -global driver=cfi.pflash01,property=secure,value=on -m 1G -display none -serial stdio -no-reboot \
        -device isa-debug-exit,iobase=0xf4,iosize=0x04 \
        -drive if=pflash,format=raw,unit=0,readonly=on,file=$ovmf/OVMF_CODE_4M.secboot.fd \
        -drive if=pflash,format=raw,unit=1,file="$vars" \
        -drive file="$disk",format=raw,if=none,id=nv -device nvme,id=nvc,serial=neo1 -device nvme-ns,drive=nv,bus=nvc,nsid=1 \
        "$@" >"$log" 2>&1
    status=$?
    set -e
}
typed 'install do nvme\r' -drive format=raw,file="$image"
echo "--- Secure Boot on: INSTALL DO from the Secure Boot image (exit $status)"
grep -a "^\[#" "$log" || true
[ "$status" -eq 33 ] || fail "INSTALL DO: exit status $status, expected 33"
grep -aq "6/6 UEFI entry Boot[0-9A-F]* \"Neo Boing Platinum OS\" (\\\\EFI\\\\neo\\\\shimx64.efi)" "$log" ||
    fail "the firmware entry does not start the shim"
typed 'install check\r'
echo "--- Secure Boot on: started from the disk (exit $status)"
grep -a "BdsDxe: starting\|Neo loader:\|DH0: is\|Secure Boot: on" "$log" || true
[ "$status" -eq 33 ] || fail "start from the disk: exit status $status, expected 33"
grep -aq "^Neo loader: starting the installed Neo" "$log" || fail "the installed loader did not start"
grep -aq "^DH0: is the Neo partition" "$log" || fail "DH0: is not the Neo partition"
grep -aq "^Secure Boot: on; shim, loader, Fortress and BOOT: all checked." "$log" || fail "the chain of trust is not whole"
grep -aq "^    shimx64.efi  *[0-9]* KiB  same as this system" "$log" || fail "INSTALL CHECK does not show the shim"
echo "SECURE BOOT TEST PASSED"
