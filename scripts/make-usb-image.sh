#!/bin/sh
# Builds a bootable Neo Boing Platinum OS image for x86_64 PCs:
#   scripts/make-usb-image.sh [default-entry]
# The image is a hybrid ISO made by grub-mkrescue: it boots from a CD or,
# written to a USB stick (dd, or Raspberry Pi Imager / balenaEtcher), on
# PCs with BIOS or UEFI. GRUB loads Fortress with Multiboot2 and the boot
# image as its first module. Prints the image's path.
#
# Menu entries: 0 Neo Boing Platinum OS (default), 1 text only, 2 the boot self-test,
# 3 restarts through the BIOS only (no warm jump), 4 the Minimum profile (step 403).
# Needs grub-pc-bin, grub-efi-amd64-bin, xorriso and mtools (Debian/Ubuntu).
set -e
cd "$(dirname "$0")/.."
default=${1:-0}
cargo build --release --quiet
bootfs=$(./scripts/make-bootfs.sh x86_64)
stage=target/usb-x86_64
rm -rf "$stage"
mkdir -p "$stage/boot/grub"
cp target/x86_64-unknown-none/release/fortress "$stage/boot/fortress"
cp "$bootfs" "$stage/boot/bootfs.tar"
# The Installer's loader (steps 675 and 678): INSTALL DO copies it to
# \EFI\neo\grubx64.efi, beside Fortress and the boot image, and the
# firmware's boot entry starts it. It carries their SHA-256 sums (step 657);
# this copy is not signed (for PCs with Secure Boot off; the Secure Boot
# image brings the signed one and the shim).
NEO_FORTRESS_SHA256=$(sha256sum target/x86_64-unknown-none/release/fortress | cut -d' ' -f1)
NEO_BOOTFS_SHA256=$(sha256sum "$bootfs" | cut -d' ' -f1)
export NEO_FORTRESS_SHA256 NEO_BOOTFS_SHA256
(cd loader && cargo build --release --quiet --target x86_64-unknown-uefi)
mkdir -p "$stage/boot/install"
cp loader/target/x86_64-unknown-uefi/release/neo-loader.efi "$stage/boot/install/grubx64.efi"
# The user guide as HTML (English and Serbian), to open on any computer
# from the stick; the Neo menu's Help points to it (guide/index.html).
mkdir -p "$stage/guide"
cp -r guide/html-en guide/html-sr "$stage/guide/"
cat > "$stage/guide/index.html" <<'HTML'
<!doctype html><meta charset="utf-8"><title>NBPOS guide</title>
<h1>Neo Boing Platinum OS</h1>
<p><a href="html-en/index.html">User guide (English)</a></p>
<p><a href="html-sr/index.html">Vodič (srpski)</a></p>
HTML
cat > "$stage/boot/grub/grub.cfg" <<CFG
# Output goes to the screen and to the first serial port. Keys come from
# the keyboard only: a serial port with nothing on it (the owner's WRX80,
# S-154 test) can read noise as key presses, stop the count and pick
# another entry, so GRUB no longer reads the serial line.
serial --unit=0 --speed=115200
terminal_input console
terminal_output console serial
# Video drivers, so GRUB can set the screen mode Fortress asks for.
insmod all_video
# Neo RTG's fallbacks (step 334): Full HD first (what Fortress asks for),
# then 1024 x 768 and 800 x 600, then whatever the card has.
set gfxpayload=1920x1080x32,1024x768x32,800x600x32,auto
# One second to pick another entry (any key stops the count); it was 3
# seconds, the longest part of the boot on a fast PC (step 444).
set timeout=1
set default=$default

# neo.dos=menu (owner, 2026-12-27): Neo DOS waits in the Neo menu until
# it is opened; the system's answers come as message windows.
menuentry "Neo Boing Platinum OS" {
    multiboot2 /boot/fortress neo.shell neo.dos=menu
    module2 /boot/bootfs.tar bootfs
    module2 /boot/fortress install:fortress
    module2 /boot/install/grubx64.efi install:grubx64.efi
    boot
}

menuentry "Neo Boing Platinum OS: text only (no desk, shows the boot log)" {
    multiboot2 /boot/fortress neo.text
    module2 /boot/bootfs.tar bootfs
    module2 /boot/fortress install:fortress
    module2 /boot/install/grubx64.efi install:grubx64.efi
    boot
}

menuentry "Neo Boing Platinum OS: boot self-test (for developers; restarts after)" {
    multiboot2 /boot/fortress neo.test
    module2 /boot/bootfs.tar bootfs
    module2 /boot/fortress install:fortress
    module2 /boot/install/grubx64.efi install:grubx64.efi
    boot
}

# Restarts always through the BIOS (no warm jump): for a PC where Neo's
# warm restart (kexec, docs/RAD.md) shows a black screen or freezes.
menuentry "Neo Boing Platinum OS: restart through the BIOS (if the warm restart freezes)" {
    multiboot2 /boot/fortress neo.shell neo.restart=bios neo.dos=menu
    module2 /boot/bootfs.tar bootfs
    module2 /boot/fortress install:fortress
    module2 /boot/install/grubx64.efi install:grubx64.efi
    boot
}

# Step 403: every part at Minimum and the effects off, this once (an old
# PC, a slow screen, or to see whether the effects are the trouble).
menuentry "Neo Boing Platinum OS: Minimum profile (effects off, this once)" {
    multiboot2 /boot/fortress neo.shell neo.level=min neo.dos=menu
    module2 /boot/bootfs.tar bootfs
    module2 /boot/fortress install:fortress
    module2 /boot/install/grubx64.efi install:grubx64.efi
    boot
}

# Step 1174: Neo (debug), Bedem's walls around every kernel heap block;
# a block written past is said in BOOTLOG (BEDEM in Neo DOS).
menuentry "Neo Boing Platinum OS: debug (Bedem walls in the kernel heap)" {
    multiboot2 /boot/fortress neo.shell neo.mungwall
    module2 /boot/bootfs.tar bootfs
    module2 /boot/fortress install:fortress
    module2 /boot/install/grubx64.efi install:grubx64.efi
    boot
}

# Dual boot (step 673): the other systems on this PC's disks, found by
# their UEFI loaders, so the firmware's boot key (F11, F8, F12) is not
# needed. UEFI only; nothing on any disk is changed.
if [ "\$grub_platform" = "efi" ]; then
    insmod part_gpt
    insmod part_msdos
    insmod fat
    insmod chain
    # No Windows row (owner, 2026-12-27): Windows started from here asks
    # for the BitLocker key. Windows starts from the firmware's boot menu
    # (F11) or through "UEFI firmware settings (BIOS)" below.
    if search --no-floppy --file --set=found /EFI/ubuntu/shimx64.efi; then
        menuentry "Linux: Ubuntu (on this PC's disk)" {
            search --no-floppy --file --set=root /EFI/ubuntu/shimx64.efi
            chainloader /EFI/ubuntu/shimx64.efi
        }
    fi
    if search --no-floppy --file --set=found /EFI/debian/shimx64.efi; then
        menuentry "Linux: Debian (on this PC's disk)" {
            search --no-floppy --file --set=root /EFI/debian/shimx64.efi
            chainloader /EFI/debian/shimx64.efi
        }
    fi
    if search --no-floppy --file --set=found /EFI/fedora/shimx64.efi; then
        menuentry "Linux: Fedora (on this PC's disk)" {
            search --no-floppy --file --set=root /EFI/fedora/shimx64.efi
            chainloader /EFI/fedora/shimx64.efi
        }
    fi
    menuentry "UEFI firmware settings (BIOS)" {
        fwsetup
    }
fi
CFG
image=target/neo-x86_64.iso
grub-mkrescue -o "$image" "$stage" >/dev/null 2>&1 || { grub-mkrescue -o "$image" "$stage"; exit 1; }
echo "$image"
