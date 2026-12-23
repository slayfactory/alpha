#!/bin/bash
# Glue: TK-1125 H-530 (order-life-draft.md), the engine turn of the order's life: cell 1504 (the gate) and copies of it whose order lives N ms
# from the start of the zone (bl) in place of the MACD life, on four grids, contexts of the step of the day before. All output in /dev/shm.
# BIN=... systemd-run --unit=tk1125-life -p CPUWeight=1000 --collect -p MemoryMax=40G bash /data/tk1125/zone/run3.sh
set -eu
P=/dev/shm/tk1125-life; T=/data/tk1125/thin-window; A=/data/tk1125/all-coins; CTX=$T/ctx-db; BIN=${BIN:?the md5-named binary}
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
# cell:ms = the life of the order from the start of the zone (bl)
SPEC="3300:20 3301:50 3302:100 3303:250 3304:500 3305:1000 3306:2000 3307:3000 3308:5000 3309:10000"
mkdir -p $P; cd $P
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"; md5sum $BIN
for p in 0 500 250 750; do
  O=$P/run/p$p; mkdir -p $O; s=$(date +%s)
  awk -F'\t' -v spec="$SPEC" 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; row=$0; base=$3; n=split(spec, c, " ");
    for(i=1;i<=n;i++){split(c[i],x,":"); $0=row; k=base;
      a=sub(/;bl=w;/, ";bl=" x[2] ";", k); if(a!=1) exit 1; $1=x[1]; $3=k; $7="life-" x[2]; print}}' $A/run/p$p/cells.in > $O/cells.in
  [ "$(wc -l < $O/cells.in)" -eq 12 ]
  $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $CTX --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log &
  e=$!
  while kill -0 $e 2>/dev/null; do
    free=$(df --output=avail -BG /dev/shm | tail -1 | tr -dc 0-9)
    if [ "$free" -lt 6 ]; then kill $e; echo "stopped: $free GB free in /dev/shm"; exit 1; fi
    sleep 2
  done
  wait $e || { tail -5 $O/stderr.log; exit 1; }
  find $O -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
  echo "grid $p wall $(( $(date +%s) - s )) s lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $O/fills.tsv)"
  a=$(awk -F'\t' 'NR==1||$1==1504' $O/fills.tsv | md5sum | cut -c1-32); b=$(md5sum < $T/run-db/p$p/fills.tsv | cut -c1-32)
  echo "grid $p gate1504 $([ $a = $b ] && echo equal || echo DIFFER)"
done
p42_lock_release
echo DONE
