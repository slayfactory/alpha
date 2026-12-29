#!/bin/bash
# Glue: TK-1125, the live 6 ms set (index.html, sitecount.wasm, data/runs/wk-v1..v4) to the box before the page goes back to 4 ms:
# tar in /dev/shm, up with rclone, read back and compared by size and md5. usage (srv): box.sh
set -euo pipefail
export LC_ALL=C
W=/dev/shm/tk1125-dec28; P=/data/pages/ml; T=$W/tk1125-site-6ms.tar; TO=box:offload-srv-2026-12-28/tk1125-site-6ms.tar
rc() { rclone --config /etc/rclone/box.conf "$@"; }
[ -z "$(rc lsf $TO 2>/dev/null)" ] || { echo "already on the box: $TO"; rc lsl $TO; exit 1; }
tar -cf $T -C $P index.html sitecount.wasm data/runs/wk-v1 data/runs/wk-v2 data/runs/wk-v3 data/runs/wk-v4
size=$(stat -c %s $T); md=$(md5sum $T | cut -c1-32); n=$(tar -tf $T | wc -l)
rc copyto $T $TO
back=$(rc cat $TO | md5sum | cut -c1-32); bsize=$(rc lsl $TO | awk '{print $1}')
echo "tar $size bytes, $n entries, md5 $md; on the box $bsize bytes, md5 $back"
[ "$back" = "$md" ] && [ "$bsize" = "$size" ] || { echo "STOP: the copy differs"; exit 1; }
rm $T; echo BOX-OK
