#!/bin/sh
# Boot test of the PC image (scripts/make-usb-image.sh): GRUB loads Fortress
# with Multiboot2, once with BIOS (SeaBIOS) and once with UEFI (OVMF), and
# the boot self-test must pass (exit status 33) both times. A third boot
# uses UEFI with no VGA card at all (only ramfb behind UEFI GOP), so the
# desk must come up on the framebuffer GRUB hands over, as on a real PC.
# Each boot has a USB controller, which UEFI firmware may place above 4 GiB.
# Needs, besides QEMU: grub-pc-bin, grub-efi-amd64-bin, xorriso, mtools, ovmf.
set -e
cd "$(dirname "$0")/.."
image=$(./scripts/make-usb-image.sh 2)
log=$(mktemp)
vars=$(mktemp)
trap 'rm -f "$log" "$vars"' EXIT
code=/usr/share/OVMF/OVMF_CODE_4M.fd
[ -f "$code" ] || code=/usr/share/OVMF/OVMF_CODE.fd
template=$(dirname "$code")/$(basename "$code" | sed 's/CODE/VARS/')
fail() { echo "USB IMAGE TEST FAILED: $1"; exit 1; }

run() { # $1 = name, rest = firmware options
    name=$1
    shift
    set +e
    timeout 120 qemu-system-x86_64 -machine q35 -m 512M -display none -serial stdio -no-reboot \
        -device isa-debug-exit,iobase=0xf4,iosize=0x04 -device qemu-xhci -device usb-kbd -smp 4 "$@" -cdrom "$image" >"$log" 2>&1
    status=$?
    set -e
    echo "--- $name (exit $status)"
    grep -a "Multiboot2\|Usable RAM\|Boot image\|Screen:\|The desk\|Self-test" "$log" || true
    [ "$status" -eq 33 ] || fail "$name: exit status $status, expected 33"
    grep -aq "Booted by a Multiboot2 loader." "$log" || fail "$name: not booted through Multiboot2"
    grep -aq "Boot image at" "$log" || fail "$name: boot image (GRUB module) not found"
    grep -aq "Screen: boot loader's framebuffer" "$log" || fail "$name: the loader's framebuffer was not used"
    grep -aq "Self-test: display service ok" "$log" || fail "$name: the desk was not drawn"
    grep -a "PCI:\|USB controller at\|USB: xHCI" "$log" || true
    grep -aq "USB: xHCI" "$log" || fail "$name: the USB controller did not start"
    grep -a "^ACPI" "$log" || true
    grep -aq "power off ready" "$log" || fail "$name: ACPI tables not read"
    # Every processor starts from a free page below 1 MiB, whatever the
    # firmware left there (step 124).
    grep -a "^SMP" "$log" || true
    grep -aq "SMP: 4 processors listed, 4 running" "$log" || fail "$name: not every processor started"
    grep -aq "Self-test: jobs on every processor ok (256 jobs on 4 of 4" "$log" || fail "$name: jobs not on every processor"
}

run BIOS
grep -aq "Screen: boot loader.s framebuffer.* 1920x1080" "$log" || fail "BIOS: the screen is not 1920x1080"
cp "$template" "$vars"
run UEFI -drive if=pflash,format=raw,readonly=on,file="$code" -drive if=pflash,format=raw,file="$vars"
grep -aq "Screen: boot loader.s framebuffer.* 1920x1080" "$log" || fail "UEFI: the screen is not 1920x1080"
cp "$template" "$vars"
run "UEFI, GOP only" -vga none -device ramfb -drive if=pflash,format=raw,readonly=on,file="$code" -drive if=pflash,format=raw,file="$vars"

# Steps 674 to 683 (11 December 2026): the Installer writes, under UEFI.
# The ISO (desk entry) installs Neo beside "Windows" on an NVMe disk like a
# Windows PC's; the PC then starts from that disk alone through the
# firmware's new boot entry, with DH0: on the Neo partition (a file written
# there is still there at the next start); at last the ISO takes it all
# away again (INSTALL UNDO) and the disk's tables are whole.
image=$(./scripts/make-usb-image.sh 0)
disk=$(mktemp)
trap 'rm -f "$log" "$vars" "$disk"' EXIT
./scripts/make-test-windows-disk.sh "$disk"
cp "$template" "$vars"
nvme="-drive file=$disk,format=raw,if=none,id=nv -device nvme,id=nvc,serial=neo1 -device nvme-ns,drive=nv,bus=nvc,nsid=1"
typed() { # $1 = seconds before typing, $2 = lines (\r between), rest = QEMU options
    wait=$1
    keys=$2
    shift 2
    set +e
    (sleep "$wait"; printf "$keys"; sleep 30; printf 'endcli\r') | timeout 150 qemu-system-x86_64 -machine q35 -m 1G \
        -display none -serial stdio -no-reboot -device isa-debug-exit,iobase=0xf4,iosize=0x04 -smp 2 \
        -drive if=pflash,format=raw,readonly=on,file="$code" -drive if=pflash,format=raw,file="$vars" \
        $nvme "$@" >"$log" 2>&1
    status=$?
    set -e
}
expect() { grep -aq "$1" "$log" || { cat "$log"; fail "missing \"$1\""; }; }
typed 15 'install do nvme\r' -cdrom "$image"
echo "--- UEFI: INSTALL DO (exit $status)"
grep -a "^\[#" "$log" || true
[ "$status" -eq 33 ] || fail "INSTALL DO: exit status $status, expected 33"
expect "^\[######..............\] 2/6 Boot files in \\\\EFI\\\\neo\\\\ (7 files"
expect "^\[################....\] 5/6 Read back: both tables' CRCs and every file's SHA-256 match"
expect "^\[####################\] 6/6 UEFI entry Boot[0-9A-F]* \"Neo Boing Platinum OS\" (\\\\EFI\\\\neo\\\\grubx64.efi), first in the order"
expect "^Neo is installed."
typed 15 'echo zdravo > dh0:install-test.txt\rinstall check\rdualboot list\rinstall undo nvme\r'
echo "--- UEFI: started from the disk (exit $status)"
grep -a "BdsDxe: starting\|Neo loader: starting\|DH0: is" "$log" || true
[ "$status" -eq 33 ] || fail "start from the disk: exit status $status, expected 33"
expect "BdsDxe: starting Boot[0-9A-F]* \"Neo Boing Platinum OS\""
expect "^Neo loader: starting the installed Neo"
expect "^DH0: is the Neo partition (partition 4 of the NVMe disk"
expect "^Wrote 7 bytes to dh0:install-test.txt"
expect "^  DH0: is on it now (Neo started from this disk)."
expect "^    fortress  *[0-9]* KiB  same as this system"
expect "^  Boot[0-9A-F]*  *1\.  Neo Boing Platinum OS"
expect "^The Installer did nothing: Neo is running from this partition now"
typed 15 'type dh0:install-test.txt\r'
expect "^zdravo"
# Step 757: the start menu of the installed Neo is a list like GRUB's
# (step 806: drawn in the Neo look; it says so on the serial port).
# Down twice and Enter pick its third entry, the boot self-test, which
# ends QEMU with 33; the firmware's setup is a row of it (Windows no longer).
set +e
(sleep 6; printf '\033[B'; sleep 1; printf '\033[B'; sleep 1; printf '\r'; sleep 60) | timeout 120 qemu-system-x86_64 \
    -machine q35 -m 1G -display none -serial stdio -no-reboot -device isa-debug-exit,iobase=0xf4,iosize=0x04 -smp 2 \
    -drive if=pflash,format=raw,readonly=on,file="$code" -drive if=pflash,format=raw,file="$vars" $nvme >"$log" 2>&1
status=$?
set -e
echo "--- UEFI: the start menu, Down Down Enter (exit $status)"
grep -a "Neo loader: start menu\|Count stopped" "$log" | tr -d '\033' || true
[ "$status" -eq 33 ] || { tail -40 "$log"; fail "start menu: exit status $status, expected 33"; }
grep -aq "start menu (izbor pri startu)" "$log" || fail "the start menu has no title"
# No Windows row since 2026-12-27 (BitLocker asked for its key).
if grep -aq "Windows (on this PC's disk)" "$log"; then fail "the start menu still has a Windows entry"; fi
grep -aq "UEFI firmware settings (BIOS)" "$log" || fail "the start menu has no firmware entry"
grep -aq "Count stopped: choose with" "$log" || fail "a key did not stop the count"
# Step 806: the menu is drawn in the Neo look (QEMU's screen can be drawn on).
grep -aq "start menu (izbor pri startu), Neo look" "$log" || fail "the start menu is not in the Neo look"
expect "Neo loader: start menu entry 3, Neo boot self-test (for developers)."
expect "Neo loader: starting Fortress (neo.test "
# Step 688, INSTALL UPDATE (the owner's wish: test a new ISO without
# installing again): an older kernel stands in \EFI\neo\ (a changed
# file), the stick refreshes it in place, and the file on DH0: stays.
printf 'an older Neo\n' > "$log.old"
mcopy -o -i "$disk@@1048576" "$log.old" ::/EFI/neo/fortress
rm -f "$log.old"
typed 15 'install update nvme\r' -drive file="$image",media=cdrom,if=none,id=cd \
    -device ide-cd,drive=cd,bus=ide.0,bootindex=0
echo "--- UEFI: INSTALL UPDATE from the ISO (exit $status)"
grep -a "updated\|Read back" "$log" || true
[ "$status" -eq 33 ] || fail "INSTALL UPDATE: exit status $status, expected 33"
expect "^  fortress ([0-9]* KiB) updated"
expect "^Read back: every updated file's SHA-256 matches."
expect "^Neo on nvme is updated (1 file)"
typed 15 'type dh0:install-test.txt\rinstall update nvme\r'
echo "--- UEFI: the updated Neo started from the disk (exit $status)"
[ "$status" -eq 33 ] || { tail -40 "$log"; fail "start after INSTALL UPDATE: exit status $status, expected 33"; }
expect "^Neo loader: starting the installed Neo"
expect "^zdravo"
# Step 690: INSTALL UPDATE ... FROM an update file on a FAT32 stick; the
# installed Neo starts from the disk, no ISO start needed. The installed
# files are this build's (an older Fortress would not start: the loader
# checks its sum), so the file is read and checked and nothing changes;
# the writing is the same as above. A damaged copy is refused.
stick=$(mktemp)
pkg=$(mktemp -d)
./scripts/make-update-package.sh "$pkg/neo-update.tar"
truncate -s 96M "$stick"
python3 - "$stick" <<'PY'
import struct, sys
start, sectors = 2048, 96 * 2048
mbr = bytearray(512)
mbr[446:462] = struct.pack("<B3sB3sII", 0, b"\xfe\xff\xff", 0x0C, b"\xfe\xff\xff", start, sectors - start)
mbr[510:512] = b"\x55\xaa"
open(sys.argv[1], "r+b").write(mbr)
PY
mformat -i "$stick@@1048576" -F -v UPDATE ::
mcopy -i "$stick@@1048576" "$pkg/neo-update.tar" ::/neo-update.tar
python3 - "$pkg/neo-update.tar" <<'PY'
import sys
d = bytearray(open(sys.argv[1], "rb").read())
d[len(d) // 2] ^= 0xFF
open(sys.argv[1], "wb").write(d)
PY
mcopy -i "$stick@@1048576" "$pkg/neo-update.tar" ::/damaged.tar
rm -rf "$pkg"
typed 15 'install update nvme from usb0:neo-update.tar\rinstall update nvme from usb0:damaged.tar\rinstall update flash\r' -drive file="$stick",format=raw,if=none,id=st0 -device qemu-xhci -device usb-storage,drive=st0
echo "--- UEFI: INSTALL UPDATE FROM a file on a FAT32 stick (exit $status)"
grep -a "Update file\|updated\|Read back" "$log" || true
[ "$status" -eq 33 ] || { tail -40 "$log"; fail "INSTALL UPDATE FROM: exit status $status, expected 33"; }
expect "^Neo loader: starting the installed Neo"
expect "^Update file usb0:neo-update.tar: [0-9]* KiB, Neo update .*every file matches its SHA-256."
expect "^Neo on nvme is already this version: nothing to update."
# The Neo menu's "Update Neo from a flash stick": the disk and the file found.
expect "^Update file USB0:neo-update.tar: [0-9]* KiB"
expect "^The Installer did nothing: usb0:damaged.tar: .* does not match its SHA-256\\|^The Installer did nothing: usb0:damaged.tar: not an update file"
rm -f "$stick"
# Steps 279, 280 and 342 (17 December 2026): Renewal, a differential
# update file and the kept earlier version. The installed boot image is
# made "older" (a few bytes changed), the delta file is made against that
# older set, so only the changed part travels; the ISO's RENEWAL shows it,
# INSTALL UPDATE builds bootfs.tar from the installed one and keeps the
# older one as prev-bootfs.tar. The older set would not start (the loader
# carries the sums of its own files), so INSTALL BACK refuses it. Then the
# kept copy is replaced by this build's (a whole set) and the installed
# Neo goes back to it from the disk.
base=$(mktemp -d)
pkg=$(mktemp -d)
for f in grubx64.efi fortress bootfs.tar; do mcopy -o -i "$disk@@1048576" "::/EFI/neo/$f" "$base/$f"; done
cp "$base/bootfs.tar" "$pkg/real-bootfs.tar"
python3 - "$base/bootfs.tar" <<'PY2'
import sys
d = bytearray(open(sys.argv[1], "rb").read())
for i in range(len(d) // 3, len(d) // 3 + 64):
    d[i] ^= 0x5A
open(sys.argv[1], "wb").write(d)
PY2
mcopy -o -i "$disk@@1048576" "$base/bootfs.tar" ::/EFI/neo/bootfs.tar
NEO_UPDATE_BASE="$base" ./scripts/make-update-package.sh "$pkg/neo-update-delta.tar"
tar -tf "$pkg/neo-update-delta.tar" | grep -q '^bootfs.tar.delta$' || fail "the differential file has no bootfs.tar.delta"
stick=$(mktemp)
truncate -s 96M "$stick"
python3 - "$stick" <<'PY2'
import struct, sys
start, sectors = 2048, 96 * 2048
mbr = bytearray(512)
mbr[446:462] = struct.pack("<B3sB3sII", 0, b"\xfe\xff\xff", 0x0C, b"\xfe\xff\xff", start, sectors - start)
mbr[510:512] = b"\x55\xaa"
open(sys.argv[1], "r+b").write(mbr)
PY2
mformat -i "$stick@@1048576" -F -v UPDATE ::
mcopy -i "$stick@@1048576" "$pkg/neo-update-delta.tar" ::/neo-update-delta.tar
usb="-drive file=$stick,format=raw,if=none,id=st0 -device qemu-xhci -device usb-storage,drive=st0"
typed 15 'mount\rrenewal\rinstall update flash\rinstall back nvme\r' -drive file="$image",media=cdrom,if=none,id=cd \
    -device ide-cd,drive=cd,bus=ide.0,bootindex=0 $usb
echo "--- UEFI: RENEWAL and a differential update from the ISO (exit $status)"
grep -a "^Renewal\|^File:\|^  bootfs\|built from\|earlier version\|Installer did nothing" "$log" || true
[ "$status" -eq 33 ] || { tail -40 "$log"; fail "differential update: exit status $status, expected 33"; }
expect "^File: USB0:neo-update-delta.tar"
expect "^New version: Neo update .*differential)"
# The news come from whatsnew.txt (step 765), its first line says the kind.
expect "^  - Release: new features."
expect "^  bootfs.tar .*changes, only the difference travels"
expect "^  bootfs.tar built from the installed one: [0-9]* KiB carried instead of [0-9]* KiB (differential update, step 280)."
expect "^  bootfs.tar ([0-9]* KiB) updated"
expect "^The earlier version is kept beside it (prev-\*, step 342)"
expect "^The Installer did nothing: the earlier version is not whole: its Neo loader was not built with this bootfs.tar"
mcopy -o -i "$disk@@1048576" ::/EFI/neo/bootfs.tar "$pkg/built-bootfs.tar"
cmp -s "$pkg/built-bootfs.tar" "$pkg/real-bootfs.tar" || fail "bootfs.tar built from the delta is not this build's"
mcopy -o -i "$disk@@1048576" "$pkg/real-bootfs.tar" ::/EFI/neo/prev-bootfs.tar
typed 15 'mount\rrenewal\rinstall back nvme\r' $usb
echo "--- UEFI: RENEWAL BACK on the installed Neo (exit $status)"
[ "$status" -eq 33 ] || { tail -40 "$log"; fail "INSTALL BACK: exit status $status, expected 33"; }
expect "^Neo loader: starting the installed Neo"
expect "^Earlier version kept to go back to: "
expect "^The installed Neo is already this version: nothing to update."
expect "^  bootfs.tar ([0-9]* KiB) back"
expect "^Neo on nvme is back at the earlier version"
rm -rf "$base" "$pkg" "$stick"
# Neo is first in the firmware's order now: the stick is picked as with
# the firmware's boot key (F11), by its boot index.
typed 15 'install undo nvme\rinstall check\r' -drive file="$image",media=cdrom,if=none,id=cd \
    -device ide-cd,drive=cd,bus=ide.0,bootindex=0
echo "--- UEFI: INSTALL UNDO from the ISO (exit $status)"
[ "$status" -eq 33 ] || fail "INSTALL UNDO: exit status $status, expected 33"
expect "^\\\\EFI\\\\neo\\\\ removed (8 files)"
expect "^The kept earlier version went with it (2 files)."
expect "^Partition 4 \"Neo\" ([0-9]* MiB) removed from both tables"
# OVMF rebuilds its list when QEMU names a boot index, and may already
# have dropped Neo's entry; either answer is right here.
expect "^UEFI entry Boot[0-9A-F]* removed.\\|^No Neo entry in the firmware's list."
expect "^Neo is not installed on this PC's disks"
# Both GPT copies whole again, with the three partitions of "Windows".
python3 - "$disk" <<'PY' || fail "the disk's tables are not whole after INSTALL UNDO"
import struct, sys, zlib
f = open(sys.argv[1], "rb")
def table(lba):
    f.seek(lba * 512)
    h = bytearray(f.read(92))
    crc = struct.unpack_from("<I", h, 16)[0]
    struct.pack_into("<I", h, 16, 0)
    assert h[:8] == b"EFI PART" and zlib.crc32(bytes(h)) == crc
    alt, ent, n, size, ecrc = struct.unpack_from("<Q", h, 32)[0], *struct.unpack_from("<QIII", h, 72)
    f.seek(ent * 512)
    e = f.read(n * size)
    assert zlib.crc32(e) == ecrc
    return alt, sum(1 for i in range(n) if any(e[i * size:i * size + 16]))
alt, used = table(1)
_, used2 = table(alt)
assert used == used2 == 3, (used, used2)
print("GPT whole: 3 partitions in both copies")
PY
# Time Traveller Rescue for the GPT (step 364): the first copy is damaged,
# CHECK sees it, REPAIR rebuilds it from the backup, SAVE keeps the table
# on a stick; then both copies are wiped and RESTORE brings them back.
gpt_whole() {
    python3 - "$disk" <<'PY' || fail "$1"
import struct, sys, zlib
f = open(sys.argv[1], "rb")
def table(lba):
    f.seek(lba * 512)
    h = bytearray(f.read(92))
    crc = struct.unpack_from("<I", h, 16)[0]
    struct.pack_into("<I", h, 16, 0)
    assert h[:8] == b"EFI PART" and zlib.crc32(bytes(h)) == crc
    alt, ent, n, size, ecrc = struct.unpack_from("<Q", h, 32)[0], *struct.unpack_from("<QIII", h, 72)
    f.seek(ent * 512)
    e = f.read(n * size)
    assert zlib.crc32(e) == ecrc
    return alt, sum(1 for i in range(n) if any(e[i * size:i * size + 16]))
alt, used = table(1)
_, used2 = table(alt)
assert used == used2 == 3, (used, used2)
PY
}
stick=$(mktemp)
truncate -s 64M "$stick"
mformat -i "$stick" -F -v RESCUE ::
python3 - "$disk" <<'PY2'
import sys
f = open(sys.argv[1], "r+b")
f.seek(512 + 40)
f.write(b"\xde\xad")
PY2
usb="-drive file=$stick,format=raw,if=none,id=st0 -device qemu-xhci -device usb-storage,drive=st0"
typed 15 'mount\rrescue gpt check nvme\rrescue gpt repair nvme yes\rrescue gpt repair nvme yes nvme\rrescue gpt check nvme\rrescue gpt save nvme usb0:gpt.neogpt\r' \
    -drive file="$image",media=cdrom,if=none,id=cd -device ide-cd,drive=cd,bus=ide.0,bootindex=0 $usb
echo "--- UEFI: RESCUE GPT CHECK, REPAIR, SAVE (exit $status)"
grep -a "^GPT on\|^  First copy\|^  Backup copy\|^  Both\|^  One\|^!!\|^Both copies\|^The partition table" "$log" || true
[ "$status" -eq 33 ] || { tail -40 "$log"; fail "RESCUE GPT: exit status $status, expected 33"; }
expect "^  First copy (start of the disk): damaged: header CRC is wrong"
expect "^  One copy is damaged: RESCUE GPT REPAIR rebuilds it from the good one."
expect "^!! To confirm, add YES and the disk's name once more"
expect "^Both copies of the table on NVME are written again from the good one."
expect "^  Both copies are good and the same."
expect "^The partition table of NVME (3 partitions, disk .*) is saved in usb0:gpt.neogpt"
gpt_whole "RESCUE GPT REPAIR did not make both tables whole"
mcopy -i "$stick" ::/gpt.neogpt - | head -c 8 | grep -q NEOGPT01 || fail "usb0:gpt.neogpt is not a saved table"
python3 - "$disk" <<'PY2'
import os, sys
f = open(sys.argv[1], "r+b")
f.seek(512)
f.write(bytes(512 * 33))
f.seek(-512 * 33, os.SEEK_END)
f.write(bytes(512 * 33))
PY2
typed 15 'mount\rrescue gpt check nvme\rspas gpt vrati nvme usb0:gpt.neogpt da nvme\r' \
    -drive file="$image",media=cdrom,if=none,id=cd -device ide-cd,drive=cd,bus=ide.0,bootindex=0 $usb
echo "--- UEFI: RESCUE GPT RESTORE after both copies were wiped (exit $status)"
grep -a "^  Both\|^The partition table\|did nothing" "$log" || true
[ "$status" -eq 33 ] || { tail -40 "$log"; fail "RESCUE GPT RESTORE: exit status $status, expected 33"; }
expect "^  Both copies are damaged: only RESCUE GPT RESTORE from a saved file can help."
expect "^Tabela particija diska NVME je vraćena\|^The partition table of NVME is back as saved in usb0:gpt.neogpt"
gpt_whole "RESCUE GPT RESTORE did not bring both tables back"
rm -f "$stick"
echo "GPT rescue: repair, save and restore work"
# SATA (steps 684 to 687): an empty SATA disk becomes Neo's whole disk
# (INSTALL DO WHOLE: a new GPT, an EFI partition formatted FAT32, Neo),
# the PC starts from it with DH0: on the Neo partition of the SATA disk,
# and DUALBOOT KEEP puts Neo back first when something moved it.
sata=$(mktemp)
truncate -s 20G "$sata"
cp "$template" "$vars"
nvme="-drive file=$sata,format=raw,if=none,id=sd -device ide-hd,drive=sd,bus=ide.3"
typed 15 'part\rinstall do whole sata0\r' -cdrom "$image"
echo "--- SATA: INSTALL DO WHOLE (exit $status)"
grep -a "^SATA\|^\[#\|^New GPT" "$log" || true
[ "$status" -eq 33 ] || fail "INSTALL DO WHOLE: exit status $status, expected 33"
expect "^SATA0: port 3, \"QEMU HARDDISK\", 20480 MiB, NCQ, 32 deep, read only (step 684)"
expect "^New GPT on SATA0: EFI system partition 512 MiB (FAT32), [0-9]* MiB for Neo."
expect "^Neo is installed."
typed 15 'echo sata > dh0:sata-test.txt\rdualboot first windows\rdualboot keep on\rmount\r'
echo "--- SATA: started from the disk (exit $status)"
grep -a "BdsDxe: starting\|DH0: is\|KEEP" "$log" || true
[ "$status" -eq 33 ] || fail "start from the SATA disk: exit status $status, expected 33"
expect "^DH0: is the Neo partition (partition 2 of the SATA0 disk"
expect "^Wrote 5 bytes to dh0:sata-test.txt"
expect "^DUALBOOT KEEP: Neo had been moved\\|^Neo is first in the firmware's list"
typed 15 'type dh0:sata-test.txt\r'
expect "^sata"
sgdisk -v "$sata" | grep -q "No problems found" || { sgdisk -v "$sata"; fail "sgdisk finds problems on the SATA disk"; }
rm -f "$sata"
# Round 107: RESTART BIOS asks the firmware to open its setup (last, for
# the variable stays in $vars). Fresh variables: the old ones still start
# the disk that is gone, then the network, before the ISO.
nvme=""
cp "$template" "$vars"
typed 15 'restart bios\r' -cdrom "$image"
expect "^UEFI: the firmware was asked to open its setup"
echo "USB IMAGE TEST PASSED"
