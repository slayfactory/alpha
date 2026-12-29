#!/bin/bash
# Glue: TK-1125 H-636, on srv: the Storage Box refused every login (29.12), so the lots and walks alone (no books) that live in
# /tmp (a tmpfs) are packed to /data, only if `/` keeps 400 MB free. Checked by size and md5. Deletes nothing of the lots.
# usage: keep.sh
set -euo pipefail
export LC_ALL=C
T=/tmp/tk1125-br/box/lots.tar.zst; D=/data/tk1125/delay-tail-lots
mkdir -p /tmp/tk1125-br/box
cd /tmp
tar --exclude='*/store' --exclude='*/books' -cf - tk1125-dt7/{fj,oct} tk1125-po/{fj,oct}/{new4,new8,new8c} | zstd -q -T4 -15 -f -o $T
size=$(stat -c %s $T); free=$(($(df --output=avail -B1 /data | tail -1)))
echo "packed $size B, free $free B"
[ $((free - size)) -ge 419430400 ] || { echo "KEEP: / would keep under 400 MB"; exit 1; }
mkdir -p $D; cp $T $D/
[ "$(md5sum < $T)" = "$(md5sum < $D/lots.tar.zst)" ] && [ "$(stat -c %s $D/lots.tar.zst)" = "$size" ] || { echo "KEEP: differs"; exit 1; }
tar -tf <(zstd -dcq $D/lots.tar.zst) | grep -c . 
md5sum $D/lots.tar.zst; echo KEEP-OK
