#!/bin/bash
# Glue: TK-1125 leverage 2, the engine pass: cell 1504 as in thin-window/run-db (context ctx-db, 4 grids) at leverage 1 (gate: fills.tsv byte
# equal to the stored one) and at leverage 2 (`rd=1000`: the lot risks 1 % of 1 000 $ = 10 $ and is at most 1 000 $; the fill cap sees it).
# systemd-run --unit=tk1125-lev2 --collect -p MemoryMax=40G bash /data/tk1125/lev2/run.sh
set -eu
P=/data/tk1125/lev2; T=/data/tk1125/thin-window; A=/data/tk1125/all-coins; BIN=$T/alpha-wickentry
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
cd $P
. $A/engine-lock.sh
PRIORITY=research p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"; md5sum $BIN
for lev in 1 2; do
  for p in 0 500 250 750; do
    f=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$f" -ge 15 ] || { echo "only $f GB free"; exit 1; }
    O=$P/x$lev/p$p; mkdir -p $O; s=$(date +%s)
    cp $T/run-db/p$p/cells.in $O/cells.in
    [ $lev = 1 ] || awk -F'\t' 'BEGIN{OFS="\t"} NR>1{$3=$3";rd=1000"; $4=$4";rd=1000"} {print}' $T/run-db/p$p/cells.in > $O/cells.in
    $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $T/ctx-db --blocks $BLOCKS --phases $p --threads 4 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log || { tail -5 $O/stderr.log; exit 1; }
    find $O -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name fills-cap.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
    g=""; [ $lev != 1 ] || g="gate $(cmp -s $O/fills.tsv $T/run-db/p$p/fills.tsv && echo equal || echo DIFFER)"
    echo "x$lev grid $p wall $(( $(date +%s) - s )) s lots $(( $(wc -l < $O/fills.tsv) - 1 )) $g"
  done
done
du -sh $P; df -h / | tail -1
echo DONE
