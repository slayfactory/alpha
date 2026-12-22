#!/bin/sh
# Glue: the engine pass of the six border cells (TK-1125, PS-1487); computes nothing.
set -eu
P=/data/tk1125/border; CTX=/data/tk1125/retune-v3/ctx/one; BIN=/data/tk1125/line-flight/alpha-wickentry.b90a731e
cd $P
md5sum $BIN
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
ONLY=${ONLY:-$(for b in 2026-10 2026-11 2026-12; do tail -n +2 $CTX/$b/windows.tsv | cut -f2; done | sort -u | grep -vx LYNUSDT | paste -sd,)}
for p in ${GRIDS:-0 500 250 750}; do
  free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -ge 20 ] || { echo "only $free GB free"; exit 1; }
  O=$P/${OUT:-run}/p$p; mkdir -p $O; s=$(date +%s)
  rc=0; $BIN retune run --stage dump-site --cells $P/cells-p$p.tsv --ctx-root $CTX --blocks $BLOCKS --only $ONLY --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 600 --out $O > $O/stdout.json 2> $O/stderr.log || rc=$?
  echo "grid $p rc=$rc $(( $(date +%s) - s )) s"; [ $rc = 0 ] || { tail -5 $O/stderr.log; exit $rc; }
  md5sum $O/fills.tsv $O/blow-orders.tsv $O/rr-lots.tsv
done
