#!/bin/bash
# Glue: TK-1125 PS-1515, the engine turn of the order short of the extreme: cell 1504 and 1731 - 1734 (bo = -0.1 / -0.3 / -0.5 / -1) on four
# grids with the contexts of the step of the day before (thin-window/ctx-db), the gate (1504 = thin-window/run-db byte for byte) and the blind
# counts (`book short` without --walk: no $). Computes nothing itself.
# systemd-run --unit=tk1125-short --collect -p MemoryMax=40G bash /data/tk1125/short/run.sh
set -eu
P=/data/tk1125/short; T=/data/tk1125/thin-window; A=/data/tk1125/all-coins; CTX=$T/ctx-db; BIN=${BIN:?the md5-named binary}
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
cd $P
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"; md5sum $BIN
for p in 0 500 250 750; do
  free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -ge 15 ] || { echo "only $free GB free"; exit 1; }
  O=$P/run/p$p; mkdir -p $O; s=$(date +%s)
  # the row of 1504 and four copies of it with one key more
  awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; base=$3; n=split("1731:0.1 1732:0.3 1733:0.5 1734:1", c, " "); for(i=1;i<=n;i++){split(c[i],x,":"); $1=x[1]; $3=base ";bo=-" x[2]; $7="short-" x[2]; print}}' $A/run/p$p/cells.in > $O/cells.in
  [ "$(wc -l < $O/cells.in)" -eq 6 ]
  $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $CTX --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log &
  e=$!; low=999
  while kill -0 $e 2>/dev/null; do
    free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -lt "$low" ] && low=$free
    if [ "$free" -lt 15 ]; then kill $e; echo "stopped: $free GB free"; exit 1; fi
    sleep 2
  done
  wait $e || { tail -5 $O/stderr.log; exit 1; }
  raw=$(du -sm $O | cut -f1)
  find $O -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
  echo "grid $p wall $(( $(date +%s) - s )) s written $raw MB kept $(du -sm $O | cut -f1) MB low $low GB lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $O/fills.tsv)"
  a=$(awk -F'\t' 'NR==1||$1==1504' $O/fills.tsv | md5sum | cut -c1-32); b=$(md5sum < $T/run-db/p$p/fills.tsv | cut -c1-32)
  echo "grid $p gate1504 $([ $a = $b ] && echo equal || echo DIFFER) rows $(awk -F'\t' '$1==1504' $O/fills.tsv | wc -l) of $(awk -F'\t' '$1==1504' $T/run-db/p$p/fills.tsv | wc -l)"
done
p42_lock_release
s=$(date +%s)
$BIN book short --run run/p0 run/p500 run/p250 run/p750 --days /data/tk1125/blow-elsewhere/days.tsv --out blind --threads 6
echo "blind wall $(( $(date +%s) - s )) s"
du -sh $P; df -h / | tail -1
echo DONE
