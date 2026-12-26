#!/bin/bash
# Glue: TK-1125 H-590 (`kb/task/TK-1125/wait-engine.md`), the engine turn: cell 1504 (live; gate 1) and its copies with the mark's wait
# (`bm`), the holds without the mark (`hd=4`; `bn=4` without br=w) and the flights 5 / 6 ms (`bf` = `ml`) plain and with the wait; one pass a
# grid. Binary = this branch's `alpha` build; context and lock as H-582 (`bounce-flight/run.sh`). Four grids, all in /dev/shm. Computes nothing.
# systemd-run --unit=tk1125-wait-engine --collect -p MemoryMax=40G -p CPUWeight=1000 bash /data/tk1125/wait-engine/run.sh
set -eu
P=/data/tk1125/wait-engine; T=/data/tk1125/thin-window; A=/data/tk1125/all-coins; CTX=$T/ctx-db; BIN=$P/alpha-wickentry
S=/dev/shm/tk1125-wait-engine/run
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
# cell:flight:keys added:br=w taken away
SPEC="6001:4:bm=0.244: 6002:4:bm=0.1: 6003:4:bm=0.366: 6004:4:bm=0.5: 6005:4:bm=0.244;bn=4: 6007:4:hd=4: 6008:4:bn=4:nobr"
SPEC="$SPEC 6105:5:: 6106:5:bm=0.244: 6205:6:: 6206:6:bm=0.244:"
cd $P
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"; md5sum $BIN
for p in 0 500 250 750; do
  O=$S/p$p; mkdir -p $O; s=$(date +%s)
  awk -F'\t' -v spec="$SPEC" 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; row=$0; n=split(spec, c, " ");
    for(i=1;i<=n;i++){split(c[i],x,":"); $0=row; k=$3; q=$4;
      if(x[2]!="4"){a=sub(/;bf=4;/, ";bf=" x[2] ";", k)+sub(/;ml=4;/, ";ml=" x[2] ";", k)+sub(/;bf=4;/, ";bf=" x[2] ";", q)+sub(/;ml=4;/, ";ml=" x[2] ";", q); if(a!=4) exit 1}
      if(x[4]=="nobr"){a=sub(/;br=w;/, ";", k)+sub(/;br=w;/, ";", q); if(a!=2) exit 1}
      if(x[3]!=""){k=k ";" x[3]; q=q ";" x[3]}
      $1=x[1]; $3=k; $4=q; $7="wait-" x[1]; print}}' $A/run/p$p/cells.in > $O/cells.in
  [ "$(wc -l < $O/cells.in)" -eq 13 ]
  $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $CTX --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log &
  e=$!
  while kill -0 $e 2>/dev/null; do
    free=$(df --output=avail -BG /dev/shm | tail -1 | tr -dc 0-9)
    if [ "$free" -lt 3 ]; then kill $e; echo "stopped: $free GB free in /dev/shm"; exit 1; fi
    sleep 2
  done
  wait $e || { tail -5 $O/stderr.log; exit 1; }
  find $O -maxdepth 1 -type f ! -name fills.tsv ! -name fills-parts.tsv ! -name blow-orders.tsv ! -name rr-lots.tsv ! -name macd-shape.tsv ! -name run.json ! -name cells.tsv ! -name cells.in ! -name stderr.log -delete
  echo "grid $p wall $(( $(date +%s) - s )) s lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $O/fills.tsv)"
  for f in fills blow-orders; do
    a=$(awk -F'\t' 'NR==1||$1==1504' $O/$f.tsv | md5sum | cut -c1-32); b=$(awk -F'\t' 'NR==1||$1==1504' $T/run-db/p$p/$f.tsv | md5sum | cut -c1-32)
    echo "grid $p gate1504 $f $([ $a = $b ] && echo equal || echo DIFFER)"
  done
done
p42_lock_release
echo DONE
