#!/usr/bin/env bash
# TK-1125 the MACD exit on event bars (protocol kb/task/TK-1125/macd-exit/event-bars-prereg.md), 1 - 18 December 2026. On srv from /data/tk1125/event-bars:
#   the dry run (grid 0, the two base rows and three event rows):  systemd-run --unit=tk1125-eventbars-dry --collect -p MemoryMax=40G flock /data/p42-engine.lock bash run-events.sh dry
#   the 34 rows on four grids (after the registration only):     systemd-run --unit=tk1125-eventbars --collect -p MemoryMax=40G flock /data/p42-engine.lock bash run-events.sh full
set -eu
P=/data/tk1125/event-bars; CTX=/data/tk1125/retune-v3/ctx/one; BIN=$P/bin/alpha-wickentry
cd $P
MODE=${1:?dry or full}
BLOCKS=2026-12:2026-12-01:2026-12-18
ONLY=$(for b in 2026-10 2026-11 2026-12; do tail -n +2 $CTX/$b/windows.tsv | cut -f2; done | sort -u | grep -vx LYNUSDT | paste -sd,)
md5sum $(readlink -f $BIN) cells-*.tsv
case $MODE in dry) GRIDS=0 ;; full) GRIDS="0 500 250 750" ;; *) echo "dry or full"; exit 2 ;; esac
for p in $GRIDS; do
  CELLS=cells-p$p.tsv; [ $MODE = dry ] && CELLS=cells-dry.tsv
  O=$P/$MODE/p$p; mkdir -p $O; s=$(date +%s)
  $BIN retune run --stage dump-site --cells $CELLS --ctx-root $CTX --blocks $BLOCKS --only $ONLY --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 600 --out $O > $O/stdout.json 2> $O/stderr.log
  echo "p$p rc=$? wall=$(( $(date +%s)-s ))s $(du -sh $O | cut -f1)"
done
# the base rows against the stored fills of the same days (`ep` aside: a running number over the blocks of a run, the stored runs start in October)
if [ $MODE = dry ]; then
  for x in "12 /data/tk1125/blow-map/run/p0/fills.tsv" "4350 /data/tk1125/ladder/p0/fills.tsv"; do
    set -- $x
    rows() { awk -F'\t' -v c=$1 '$1==c && $3=="2026-12"' $2 | cut -f1-3,5- | LC_ALL=C sort; }
    echo "cell $1: stored $(rows $1 $2 | wc -l), new $(rows $1 dry/p0/fills.tsv | wc -l), differ $(LC_ALL=C comm -3 <(rows $1 $2) <(rows $1 dry/p0/fills.tsv) | wc -l)"
  done
fi
