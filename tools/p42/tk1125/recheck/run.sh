#!/bin/bash
# Glue: TK-1125 PS-1508, the engine turn of the re-check map: 31 cells (cells.sh) on every contract, four grids in one queue turn; computes nothing.
# systemd-run --unit=tk1125-recheck --collect -p MemoryMax=40G -p CPUQuota=600% bash /data/tk1125/recheck/run.sh        (probe: ... run.sh probe = 3 days, grid 0)
set -eu
P=/data/tk1125/recheck; A=/data/tk1125/all-coins; CTX=/data/tk1125/blow-elsewhere/ctx; BIN=/data/tk1125/next-extreme/alpha-wickentry.8d332bbe
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
PHASES="0 500 250 750"; DIR=$P/run
if [ "${1:-}" = probe ]; then BLOCKS=2026-10:2026-10-01:2026-10-03; PHASES=0; DIR=$P/probe; fi
cd $P
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"; md5sum $BIN $CTX/*/windows.tsv $CTX/*/ticks.tsv
for p in $PHASES; do
  free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -ge 15 ] || { echo "only $free GB free"; exit 1; }
  O=$DIR/p$p; mkdir -p $O; s=$(date +%s)
  bash $P/cells.sh $A/run/p$p/cells.in $O/cells.in
  $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $CTX --blocks $BLOCKS --phases $p --threads 6 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log &
  e=$!; low=999
  # the run is stopped under 15 GB free on /
  while kill -0 $e 2>/dev/null; do
    free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -lt "$low" ] && low=$free
    if [ "$free" -lt 15 ]; then kill $e; echo "stopped: $free GB free"; exit 1; fi
    sleep 2
  done
  wait $e || { tail -5 $O/stderr.log; exit 1; }
  raw=$(du -sm $O | cut -f1)
  find $O -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
  echo "grid $p wall $(( $(date +%s) - s )) s written $raw MB kept $(du -sm $O | cut -f1) MB low $low GB lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $O/fills.tsv)"
  if [ "${1:-}" != probe ]; then
    # gate: cell 1700 = cell 1504 of the all-coins run in every column of fills.tsv but the cell id
    a=$(awk -F'\t' 'BEGIN{OFS="\t"} $1==1504{$1=""; print}' $A/run/p$p/fills.tsv | md5sum | cut -c1-32); b=$(awk -F'\t' 'BEGIN{OFS="\t"} $1==1700{$1=""; print}' $O/fills.tsv | md5sum | cut -c1-32)
    echo "grid $p gate1504 $([ $a = $b ] && echo equal || echo DIFFER) rows $(awk -F'\t' '$1==1700' $O/fills.tsv | wc -l) of $(awk -F'\t' '$1==1504' $A/run/p$p/fills.tsv | wc -l)"
  fi
  # 1730 (no dead keys) = 1700 in every column but the id and `centre`
  c=$(awk -F'\t' 'NR==1{for(i=1;i<=NF;i++)if($i=="centre")k=i} END{print k}' $O/fills.tsv)
  a=$(awk -F'\t' -v k=$c 'BEGIN{OFS="\t"} $1==1700{$1=""; $k=""; print}' $O/fills.tsv | md5sum | cut -c1-32); b=$(awk -F'\t' -v k=$c 'BEGIN{OFS="\t"} $1==1730{$1=""; $k=""; print}' $O/fills.tsv | md5sum | cut -c1-32)
  echo "grid $p gate-dead-keys $([ $a = $b ] && echo equal || echo DIFFER) rows $(awk -F'\t' '$1==1730' $O/fills.tsv | wc -l)"
done
df -h / | tail -1
echo DONE
