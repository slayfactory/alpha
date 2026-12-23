#!/bin/bash
# Glue: TK-1125 H-528 amendment 3 (zone-pause-amendment-3.md), the engine turn of the owner's zone: the zone starts at the first print 5 % away, a
# pause, one limit at the peak of the zone so far. Cell 1504 (the gate) and copies of it with the engine's own delay form (bd = pause + 4 ms
# of flight, no bounce asked) on four grids, contexts of the step of the day before. All output in /dev/shm. Computes nothing itself.
# BIN=... systemd-run --unit=tk1125-zone2 --collect -p MemoryMax=40G bash /data/tk1125/zone/run2.sh
set -eu
P=/dev/shm/tk1125-zone2; T=/data/tk1125/thin-window; A=/data/tk1125/all-coins; CTX=$T/ctx-db; BIN=${BIN:?the md5-named binary}
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
# cell:form:ms:bounce % (d = the pause from the start of the zone, bd = ms + 4; n = the peak has stood ms, bn, off it by the bounce)
SPEC="3100:d:2:0 3101:d:4:0 3102:d:6:0 3103:d:8:0 3104:d:10:0 3105:d:15:0 3106:d:20:0 3107:d:30:0 3108:d:40:0 3109:d:75:0 3110:d:150:0 3111:d:350:0 3112:d:700:0 3113:d:1500:0 3200:n:1:0.1 3201:n:2:0.1 3202:n:4:0.1 3203:n:8:0.1 3204:n:15:0.1 3205:n:30:0.1 3206:n:50:0.1 3207:n:100:0.1 3208:n:250:0.1 3209:n:500:0.1 3210:n:1000:0.1 3220:n:1:1 3221:n:8:1 3222:n:50:1 3223:n:250:1"
mkdir -p $P; cd $P
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"; md5sum $BIN
for p in 0 500 250 750; do
  O=$P/run/p$p; mkdir -p $O; s=$(date +%s)
  awk -F'\t' -v spec="$SPEC" 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; row=$0; base=$3; n=split(spec, c, " ");
    for(i=1;i<=n;i++){split(c[i],x,":"); $0=row; k=base;
      if(x[2]=="d"){a=sub(/;bb=2;/, ";bd=" (x[3]+4) ";", k); b=sub(/;bx=2;br=w/, "", k)}
      else{a=sub(/;bb=2;/, ";bb=" x[4] ";", k); b=sub(/;br=w/, ";bn=" x[3], k)}
      if(a!=1||b!=1) exit 1; $1=x[1]; $3=k; $7="zone-" x[2] "-" x[3] "-" x[4]; print}}' $A/run/p$p/cells.in > $O/cells.in
  [ "$(wc -l < $O/cells.in)" -eq 31 ]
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
