#!/bin/bash
# Glue: TK-1125 PS-1510 C, the engine passes after the rule of the thin window: cell 1504 on four grids (tail 1800 s) with the contexts of
# blow-elsewhere (run/) and with the step of the day before (run-db/), and grid 0 of the stored pass spec6 (ladder cells beside blow cells).
# systemd-run --unit=tk1125-thin --collect -p MemoryMax=40G bash /data/tk1125/thin-window/run.sh
set -eu
P=/data/tk1125/thin-window; A=/data/tk1125/all-coins; CTX=/data/tk1125/blow-elsewhere/ctx; BIN=$P/alpha-wickentry
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
cd $P
. $A/engine-lock.sh
PRIORITY=research p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"; md5sum $BIN
python3 -I $P/ctx_db.py $CTX $P/ctx-db
free() { f=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$f" -ge 15 ] || { echo "only $f GB free"; exit 1; }; }
keep() { find $1 -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete; }
for set in run run-db; do
  c=$CTX; [ $set = run ] || c=$P/ctx-db
  for p in 0 500 250 750; do
    free; O=$P/$set/p$p; mkdir -p $O; s=$(date +%s)
    awk -F'\t' 'NR==1||$1==1504' $A/run/p$p/cells.in > $O/cells.in
    [ "$(wc -l < $O/cells.in)" -eq 2 ]
    $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $c --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log || { tail -5 $O/stderr.log; exit 1; }
    keep $O
    echo "$set grid $p wall $(( $(date +%s) - s )) s lots $(( $(wc -l < $O/fills.tsv) - 1 ))"
  done
done
S=/data/tk1125/spec6; C1=/data/tk1125/retune-v3/ctx/one; free; O=$P/spec6-p0; mkdir -p $O; s=$(date +%s)
ONLY=$(for b in 2026-10 2026-11 2026-12; do tail -n +2 $C1/$b/windows.tsv | cut -f2; done | sort -u | grep -vx LYNUSDT | paste -sd,)
$BIN retune run --stage dump-site --cells $S/cells-p0.tsv --ctx-root $C1 --blocks $BLOCKS --only $ONLY --phases 0 --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 600 --out $O > $O/stdout.json 2> $O/stderr.log || { tail -5 $O/stderr.log; exit 1; }
keep $O
echo "spec6 grid 0 wall $(( $(date +%s) - s )) s fills $(cmp -s $S/run/p0/fills.tsv $O/fills.tsv && echo equal || echo DIFFER)"
du -sh $P; df -h / | tail -1
echo DONE
