#!/bin/bash
# Glue: TK-1125 new-day chain, the one command that publishes the staged books (after the verifier): first the live set (index.html,
# sitecount.wasm, the four books' data) to the box, read back and compared (`week-dec28/box.sh`), then `site-sets/publish.py`.
# The way back: back.sh with the same days. usage (srv): publish.sh <first> <last>
set -euo pipefail
. "$(dirname "$0")/env.sh"
E=$W/exp; T=$W/live-before-$L.tar; TO=box:offload-srv-2026-12-30/tk1125-site-before-$L.tar
rc() { rclone --config /etc/rclone/box.conf "$@"; }
if [ -n "$(rc lsf $TO 2>/dev/null)" ]; then echo "the live set before $L is on the box already: $TO (not written again)"; else
  tar -cf $T -C $P index.html sitecount.wasm data/runs/wk-v1 data/runs/wk-v2 data/runs/wk-v3 data/runs/wk-v4
  size=$(stat -c %s $T); md=$(md5sum $T | cut -c1-32)
  rc copyto $T $TO
  back=$(rc cat $TO | md5sum | cut -c1-32); bsize=$(rc lsl $TO | awk '{print $1}')
  echo "live set: $size bytes, md5 $md; on the box $bsize bytes, md5 $back"
  [ "$back" = "$md" ] && [ "$bsize" = "$size" ] || { echo "STOP: the copy differs, nothing published"; exit 1; }
  rm -f "${T:?}"
fi
python3 -I $SRC/tools/p42/tk1125/site-sets/publish.py $E/page $P $E/page/index.html
bash $GLUE/stage.sh $F $L remove
echo PUBLISHED
