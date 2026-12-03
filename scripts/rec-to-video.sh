#!/bin/sh
# Turns the pictures RECORD made (t/rec-NN-FFFF.qoi) into one MP4 video.
#
#   scripts/rec-to-video.sh <folder or disk image> [take] [fps] [out.mp4]
#
# <folder>      a folder with the .qoi files (copied off the Neo computer)
# <disk image>  a Neo disk (DH0:, an ustar file, e.g. QEMU's -drive) after
#               RECORD ... DH0: the frames are read out of it with tar
# take          the take's number, 1 by default (rec-01-*)
# fps           the pictures a second RECORD used, 5 by default
# out.mp4       rec-NN.mp4 by default
#
# Needs ffmpeg 5.1 or newer (it reads QOI) and tar. The video is H.264 in
# yuv420p, so every phone, browser and video site plays it; GRAB pictures
# (grab-NNN.qoi) become PNG with: ffmpeg -i grab-001.qoi grab-001.png
set -e
src=${1:?usage: rec-to-video.sh <folder or disk image> [take] [fps] [out.mp4]}
take=$(printf '%02d' "${2:-1}")
fps=${3:-5}
out=${4:-rec-$take.mp4}
command -v ffmpeg >/dev/null || { echo "ffmpeg is needed (5.1 or newer, for QOI)"; exit 1; }
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
if [ -d "$src" ]; then
    find "$src" -name "rec-$take-*.qoi" -exec cp {} "$work/" \;
else
    # The Neo disk is append-only: the newest copy of a name is the last one,
    # and tar keeps the last copy when it extracts.
    tar -xf "$src" -C "$work" --wildcards "t/rec-$take-*.qoi" 2>/dev/null || true
    [ -d "$work/t" ] && mv "$work"/t/*.qoi "$work/" 2>/dev/null || true
fi
n=$(find "$work" -maxdepth 1 -name "rec-$take-*.qoi" | wc -l)
[ "$n" -gt 0 ] || { echo "no pictures rec-$take-*.qoi in $src"; exit 1; }
# Frames are numbered from 0001; the size is made even for yuv420p.
ffmpeg -loglevel error -y -framerate "$fps" -start_number 1 -i "$work/rec-$take-%04d.qoi" \
    -vf "pad=ceil(iw/2)*2:ceil(ih/2)*2" -c:v libx264 -pix_fmt yuv420p -movflags +faststart "$out"
echo "$n pictures at $fps a second: $out"
