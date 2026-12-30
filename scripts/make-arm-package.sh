#!/bin/sh
# Step 873: the Neo ARM package for a phone (or any Linux or macOS
# computer) as the ARM tester, without flashing anything. The phone runs
# QEMU inside Termux: no root, no unlocked boot loader, nothing written to
# the phone's system. The tester types in Neo DOS over the serial console;
# everything Neo says is kept in neo-arm-report.txt, which goes back the
# same way as a PC tester's report (mail, chat, a stick).
#
#   scripts/make-arm-package.sh [out-dir]   -> <out-dir>/NBPOS-ARM-....zip
#
# Inspired by: Limbo PC Emulator (Android, 2012, to be checked), Termux
# (Fredrik Fornwall, Android, 2015), UTM SE (iOS, 2023).
set -e
cd "$(dirname "$0")/.."
out=${1:-target/arm-package}
cargo build --release --target aarch64-unknown-none
python3 scripts/elf2image.py target/aarch64-unknown-none/release/fortress target/fortress-aarch64.img
bootfs=$(./scripts/make-bootfs.sh aarch64)
disk=$(./scripts/make-bootfs.sh aarch64 disk)
commit=$(git rev-parse --short HEAD)
step=$(grep -o 'S-[0-9]*' docs/PROGRESS.md | tail -1 | tr -d 'S-')
[ -n "$step" ] || step=0
name="NBPOS-ARM-0.1-dev_NDOS-0.7_F-0.1.0_S-${step}_${commit}_$(date -u +%Y-%m-%d)"
dir="$out/$name"
rm -rf "$dir"
mkdir -p "$dir"
cp target/fortress-aarch64.img "$dir/"
cp "$bootfs" "$dir/bootfs-aarch64.tar"
cp "$disk" "$dir/disk-aarch64.img"
cp scripts/phone/start-neo-arm.sh scripts/phone/start-neo-arm-screen.sh "$dir/"
cp scripts/phone/ARM-TEST-sr.md scripts/phone/ARM-TEST-en.md "$dir/"
chmod +x "$dir"/*.sh
(cd "$dir" && sha256sum fortress-aarch64.img bootfs-aarch64.tar disk-aarch64.img > SHA256SUMS)
(cd "$out" && rm -f "$name.zip" && zip -qr "$name.zip" "$name" && sha256sum "$name.zip" > "$name.zip.sha256")
echo "$out/$name.zip"
