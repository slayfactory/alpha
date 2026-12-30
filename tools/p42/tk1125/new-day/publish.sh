#!/bin/bash
# Glue: TK-1125 new-day chain, the one command that publishes the staged books (after the verifier): first the live set (index.html,
# sitecount.wasm, the four books' data) to the box, read back and compared (`week-dec28/box.sh`), then `site-sets/publish.py`.
# The way back: back.sh with the same days. usage (srv): publish.sh <first> <last>
set -euo pipefail
. "$(dirname "$0")/env.sh"
E=$W/exp; T=$W/live-before-$L.tar; TO=${TO:-box:offload-srv-2026-12-30/tk1125-site-before-$L.tar}
# `<size> <md5>` of the copy proved on the box: written only after the read back
OK=$W/backup-$L.ok
rc() { rclone --config /etc/rclone/box.conf "$@"; }
there() { echo "$(rc lsl $TO 2>/dev/null | awk '{print $1}') $(rc cat $TO 2>/dev/null | md5sum | cut -c1-32)"; }
if [ -s $OK ]; then
  [ "$(there)" = "$(cat $OK)" ] || { echo "STOP: the copy on the box ($TO) is not the one proved ($OK: $(cat $OK)), nothing published"; exit 1; }
  echo "the live set before $L is on the box, proved again: $(cat $OK)"
else
  tar -cf $T -C $P index.html sitecount.wasm data/runs/wk-v1 data/runs/wk-v2 data/runs/wk-v3 data/runs/wk-v4
  want="$(stat -c %s $T) $(md5sum $T | cut -c1-32)"
  if [ -n "$(rc lsf $TO 2>/dev/null)" ]; then
    [ "$(there)" = "$want" ] || { echo "STOP: the box holds another file as $TO (not this live set): look at it and remove it by hand, nothing published"; exit 1; }
  else
    rc copyto $T $TO
    got=$(there)
    [ "$got" = "$want" ] || { rc deletefile $TO; echo "STOP: the copy differs ($got, wanted $want) and is removed from the box, nothing published"; exit 1; }
  fi
  echo "$want" > $OK
  echo "live set: $want (bytes, md5), the same on the box"
  rm -f "${T:?}"
fi
python3 -I $SRC/tools/p42/tk1125/site-sets/publish.py $E/page $P $E/page/index.html
bash $GLUE/stage.sh $F $L remove
echo PUBLISHED
