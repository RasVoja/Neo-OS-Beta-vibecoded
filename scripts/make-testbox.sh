#!/bin/sh
# Makes the Neo test box (step 811): the latest ISO, the start scripts for
# Windows, Linux and macOS and the README (SR, EN) in one zip.
#   scripts/make-testbox.sh <iso> [<out.zip>]
set -eu
iso=${1:?usage: scripts/make-testbox.sh <iso> [<out.zip>]}
out=${2:-target/neo-testbox.zip}
root=$(cd "$(dirname "$0")/.." && pwd)
stage=$(mktemp -d)
mkdir "$stage/neo-testbox"
cp "$root/scripts/testbox/neo-testbox.sh" "$root/scripts/testbox/neo-testbox.bat" \
    "$root/scripts/testbox/README.md" "$root/scripts/testbox/README.sr.md" "$stage/neo-testbox/"
cp "$iso" "$stage/neo-testbox/"
# Windows wants CR LF in a .bat file.
sed 's/$/\r/' "$root/scripts/testbox/neo-testbox.bat" >"$stage/neo-testbox/neo-testbox.bat"
rm -f "$out"
mkdir -p "$(dirname "$out")"
out_abs=$(cd "$(dirname "$out")" && pwd)/$(basename "$out")
(cd "$stage" && zip -qr -9 "$out_abs" neo-testbox)
rm -rf "$stage"
echo "Neo test box: $out ($(du -h "$out" | cut -f1))"
