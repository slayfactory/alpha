#!/bin/bash
# Glue: TK-1125 H-636, on srv: the lots that live in /tmp (a tmpfs), books included, packed in /tmp and copied straight to the
# Storage Box with `rclone copy` (not through `/box`: its cache lives on the full disk), checked by size and md5. Deletes
# nothing. usage: box.sh
set -euo pipefail
export LC_ALL=C
C=/etc/rclone/box.conf; TO=box:offload-srv-2026-12-28; O=/tmp/tk1125-br/box; F=tk1125-delay-tail-lots-full.tar.zst
mkdir -p $O; s=$(date +%s)
[ "$(df --output=avail -BM /tmp | tail -1 | tr -dc 0-9)" -ge 2500 ] || { echo "STOP: under 2500 MB on /tmp"; exit 1; }
cd /tmp
tar -cf - tk1125-dt7/fj tk1125-dt7/oct tk1125-po/{fj,oct}/{new4,new8,new8c} | zstd -q -T4 -f -o $O/$F
size=$(stat -c %s $O/$F); sum=$(md5sum < $O/$F | cut -d' ' -f1)
rclone copy $O/$F $TO --config $C
there=$(rclone lsl $TO/$F --config $C | awk '{print $1}')
far=$(rclone md5sum $TO/$F --config $C | cut -d' ' -f1)
echo "size sent $size there $there; md5 sent $sum there $far; files $(tar -tf <(zstd -dcq $O/$F) | grep -c .)"
[ "$size" = "$there" ] && [ "$sum" = "$far" ] || { echo "BOX: differs"; exit 1; }
echo "BOX-OK $TO/$F in $(( $(date +%s) - s )) s"
