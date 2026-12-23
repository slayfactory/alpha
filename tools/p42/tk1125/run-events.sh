#!/usr/bin/env bash
# TK-1125 the MACD exit on event bars (protocol kb/task/TK-1125/macd-exit/event-bars-prereg.md), 1 - 18 December 2026, 30 rows. On srv from /data/tk1125/event-bars:
#   the dry run (grid 0; counts only, no money is printed):  systemd-run --unit=tk1125-eventbars-dry --collect -p MemoryMax=40G flock /data/p42-engine.lock bash run-events.sh dry
#   the four grids and the reading (after the registration only):  systemd-run --unit=tk1125-eventbars --collect -p MemoryMax=40G flock /data/p42-engine.lock bash run-events.sh full
set -eu
P=/data/tk1125/event-bars; CTX=/data/tk1125/retune-v3/ctx/one; BIN=$P/bin/alpha-wickentry
cd $P
MODE=${1:?dry or full}
BLOCKS=2026-12:2026-12-01:2026-12-18
ONLY=$(for b in 2026-10 2026-11 2026-12; do tail -n +2 $CTX/$b/windows.tsv | cut -f2; done | sort -u | grep -vx LYNUSDT | paste -sd,)
md5sum $(readlink -f $BIN) cells-*.tsv
case $MODE in dry) GRIDS=0 ;; full) GRIDS="0 500 250 750" ;; *) echo "dry or full"; exit 2 ;; esac
RUNS=
for p in $GRIDS; do
  O=$P/$MODE/p$p; rm -rf $O; mkdir -p $O; s=$(date +%s); rc=0
  $BIN retune run --stage dump-site --cells cells-p$p.tsv --ctx-root $CTX --blocks $BLOCKS --only $ONLY --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 600 --out $O > $O/stdout.json 2> $O/stderr.log || rc=$?
  echo "p$p rc=$rc wall=$(( $(date +%s)-s ))s $(du -sh $O | cut -f1)"
  [ $rc -eq 0 ] || { tail -5 $O/stderr.log; exit $rc; }
  RUNS="$RUNS $O"
done
# MAIN = 207 (dollars k = 12 on the ladder); `@` = the row whose bars of the first 5 s pick the quarter of lots with the densest flow; `--sizes` = the rows of one clock
$BIN book events --run $RUNS --names cells-p0.tsv --out $P/$MODE/read \
  --group 12:101-114@107 --group 4350:201-214@207 \
  --sizes 103-105 --sizes 106-108 --sizes 109-111 --sizes 112-114 --sizes 203-205 --sizes 206-208 --sizes 209-211 --sizes 212-214
cat $P/$MODE/read/counts.tsv
# the base rows against the stored fills of the same days (`ep` aside: a running number over the blocks of a run, the stored runs start in October)
if [ $MODE = dry ]; then
  for x in "12 /data/tk1125/blow-map/run/p0/fills.tsv" "4350 /data/tk1125/ladder/p0/fills.tsv"; do
    set -- $x
    rows() { awk -F'\t' -v c=$1 '$1==c && $3=="2026-12"' $2 | cut -f1-3,5- | LC_ALL=C sort; }
    echo "cell $1: stored $(rows $1 $2 | wc -l), new $(rows $1 dry/p0/fills.tsv | wc -l), differ $(LC_ALL=C comm -3 <(rows $1 $2) <(rows $1 dry/p0/fills.tsv) | wc -l)"
  done
  # the base rows against themselves: every difference must be 0
  $BIN book events --run $RUNS --out $P/$MODE/self --group 12:12 --group 4350:4350
  awk -F'\t' 'NR>1 { n++; if ($4 != 0 || $5 != 0) bad++ } END { printf "base against itself: %d rows, %d not zero\n", n, bad+0 }' $P/$MODE/self/level.tsv
fi
