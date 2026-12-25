#!/bin/bash
# Glue: TK-1125 H-582 (`kb/task/TK-1125/bounce-flight.md`), the engine turn: cell 1504 (live: bounce 2 %, flight 4 ms; gate) and its copies
# with the bounce `bb` (0.5 / 1 / 1.5 / 2 / 3 %) and the flight `bf` = `ml` (2 / 4 / 8 / 12 / 20 ms), 25 cells in one pass a grid.
# Cell id 4000 + 10 * bounce index + flight index; (2 %, 4 ms) is 1504 itself. Binary, context and launcher as H-574 (`life-flight/run.sh`).
# Four grids. Everything stays in /dev/shm. Computes nothing.
# systemd-run --unit=tk1125-bounce-flight --collect -p MemoryMax=40G -p CPUWeight=1000 bash /data/tk1125/bounce-flight/run.sh
set -eu
P=/data/tk1125/bounce-flight; T=/data/tk1125/thin-window; A=/data/tk1125/all-coins; CTX=$T/ctx-db; BIN=/data/tk1125/reject/alpha-wickentry-nr
S=/dev/shm/tk1125-bounce-flight/run
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
# cell:bounce:flight
SPEC=""
bi=0
for b in 0.5 1 1.5 2 3; do
  bi=$((bi + 1)); di=0
  for d in 2 4 8 12 20; do
    di=$((di + 1))
    [ "$b:$d" = 2:4 ] || SPEC="$SPEC $((4000 + 10 * bi + di)):$b:$d"
  done
done
cd $P
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"; md5sum $BIN
for p in 0 500 250 750; do
  O=$S/p$p; mkdir -p $O; s=$(date +%s)
  awk -F'\t' -v spec="$SPEC" 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; row=$0; n=split(spec, c, " ");
    for(i=1;i<=n;i++){split(c[i],x,":"); $0=row; k=$3; q=$4;
      if(x[2]!="2"){a=sub(/;bb=2;/, ";bb=" x[2] ";", k)+sub(/;bb=2;/, ";bb=" x[2] ";", q); if(a!=2) exit 1}
      if(x[3]!="4"){a=sub(/;bf=4;/, ";bf=" x[3] ";", k)+sub(/;ml=4;/, ";ml=" x[3] ";", k)+sub(/;bf=4;/, ";bf=" x[3] ";", q)+sub(/;ml=4;/, ";ml=" x[3] ";", q); if(a!=4) exit 1}
      $1=x[1]; $3=k; $4=q; $7="bf-bb" x[2] "-" x[3] "ms"; print}}' $A/run/p$p/cells.in > $O/cells.in
  [ "$(wc -l < $O/cells.in)" -eq 26 ]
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
  a=$(awk -F'\t' 'NR==1||$1==1504' $O/fills.tsv | md5sum | cut -c1-32); b=$(md5sum < $T/run-db/p$p/fills.tsv | cut -c1-32)
  echo "grid $p gate1504 $([ $a = $b ] && echo equal || echo DIFFER)"
done
p42_lock_release
echo DONE
