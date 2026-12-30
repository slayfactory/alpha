#!/bin/bash
# Glue: TK-1125 new-day chain, the way back from publish.sh: the live set of before it (index.html, sitecount.wasm, the four books)
# from the box onto the page. The new days' tick files stay (no older trade reads them as other than its own window or a wider one).
# usage (srv): back.sh <first> <last>
set -euo pipefail
. "$(dirname "$0")/env.sh"
T=$W/live-before-$L.tar; TO=${TO:-box:offload-srv-2026-12-30/tk1125-site-before-$L.tar}; OK=$W/backup-$L.ok
mkdir -p $W
rclone --config /etc/rclone/box.conf copyto $TO $T
[ ! -s $OK ] || [ "$(stat -c %s $T) $(md5sum $T | cut -c1-32)" = "$(cat $OK)" ] || { echo "STOP: not the copy publish.sh proved ($OK), the page untouched"; exit 1; }
tar -tf $T > $W/back.list
grep -qx index.html $W/back.list || { echo "STOP: not the live set"; exit 1; }
for b in 1 2 3 4; do rm -rf "${P:?}/data/runs/wk-v${b:?}"; tar -xf $T -C $P data/runs/wk-v$b; done
tar -xf $T -C $P index.html sitecount.wasm
rm -f "${T:?}"
md5sum $P/index.html $P/sitecount.wasm; echo BACK
