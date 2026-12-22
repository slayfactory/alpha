#!/usr/bin/env bash
# TK-1125 the working line (PS-1482): 15 cells x 4 grids, the engine and contexts of the map of the blow (PS-1476). Start after the registration.
# systemd-run --unit=tk1125-line --collect -p MemoryMax=40G flock /data/p42-engine.lock bash /data/tk1125/line/run-line.sh
set -eu
P=/data/tk1125/line; CTX=/data/tk1125/retune-v3/ctx/one; BIN=/data/tk1125/risk-reward/bin/parts
cd $P
md5sum -c <<M
ab7af90e4a829ddb7e852dd9c1bf0e73  $BIN
M
md5sum cells-p*.tsv cells-read.tsv
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
# ONLY=LYNUSDT OUT=run-lyn: the coin the main run leaves out, as its own row
ONLY=${ONLY:-$(for b in 2026-10 2026-11 2026-12; do tail -n +2 $CTX/$b/windows.tsv | cut -f2; done | sort -u | grep -vx LYNUSDT | paste -sd,)}
for p in ${GRIDS:-0 500 250 750}; do
  free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -ge 20 ] || { echo "only $free GB free"; exit 1; }
  O=$P/${OUT:-run}/p$p; mkdir -p $O; s=$(date +%s)
  rc=0; $BIN retune run --stage dump-site --cells $P/cells-p$p.tsv --ctx-root $CTX --blocks $BLOCKS --only $ONLY --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 600 --out $O > $O/stdout.json 2> $O/stderr.log || rc=$?
  echo "p$p rc=$rc wall=$(( $(date +%s)-s ))s $(du -sh $O | cut -f1)"
  [ $rc -eq 0 ] || exit $rc
  md5sum $O/fills.tsv $O/blow-orders.tsv $O/rr-lots.tsv
done
df -h / | tail -1
