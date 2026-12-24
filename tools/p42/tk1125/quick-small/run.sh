#!/bin/bash
# Glue: TK-1125 H-539 (quick-small-draft.md), the engine turn: cell 1504 (gate), 3300 = `bl=20` at 5 % (gate against the stored run of
# H-530, zone/run3.sh), 3600 = `be=3;bl=20` (the main), 3601 = the main with the network at 8 ms (`bf` = `ml` = 8). Four grids, context
# thin-window/ctx-db, the binary of H-536 as it is. 1808 (live at 8 ms) is taken from H-536's runs. Fills stay in KEEP. Computes nothing.
# systemd-run --unit=tk1125-quick --collect -p MemoryMax=40G -p CPUWeight=1000 bash /data/tk1125/quick/run.sh
set -eu
P=/data/tk1125/quick; T=/data/tk1125/thin-window; A=/data/tk1125/all-coins; CTX=$T/ctx-db; BIN=/data/tk1125/reject/alpha-wickentry-nr
S=/dev/shm/tk1125-quick; KEEP=${KEEP:-/dev/shm/tk1125-quick-run}; OLD=/dev/shm/tk1125-life/run
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
# cell:border:life:d
SPEC="3300:5:20:4 3600:3:20:4 3601:3:20:8"
mkdir -p $P; cd $P
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"; md5sum $BIN
rm -rf $S
for p in 0 500 250 750; do
  O=$S/p$p; mkdir -p $O $KEEP/p$p; s=$(date +%s)
  awk -F'\t' -v spec="$SPEC" 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; row=$0; n=split(spec, c, " ");
    for(i=1;i<=n;i++){split(c[i],x,":"); $0=row; k=$3; q=$4;
      a=sub(/;bl=w;/, ";bl=" x[3] ";", k)+sub(/;bl=w;/, ";bl=" x[3] ";", q); if(a!=2) exit 1
      if(x[2]!=5){a=sub(/;be=5;/, ";be=" x[2] ";", k)+sub(/;be=5;/, ";be=" x[2] ";", q); if(a!=2) exit 1}
      if(x[4]!=4){a=sub(/;bf=4;/, ";bf=" x[4] ";", k)+sub(/;ml=4;/, ";ml=" x[4] ";", k)+sub(/;bf=4;/, ";bf=" x[4] ";", q)+sub(/;ml=4;/, ";ml=" x[4] ";", q); if(a!=4) exit 1}
      $1=x[1]; $3=k; $4=q; $7="quick-be" x[2] "-bl" x[3] "-" x[4] "ms"; print}}' $A/run/p$p/cells.in > $O/cells.in
  [ "$(wc -l < $O/cells.in)" -eq 5 ]
  $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $CTX --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log || { tail -5 $O/stderr.log; exit 1; }
  for f in fills.tsv fills-parts.tsv fills-cap.tsv macd-shape.tsv blow-orders.tsv rr-lots.tsv run.json cells.tsv cells.in stderr.log; do
    [ ! -e $O/$f ] || cp $O/$f $KEEP/p$p/
  done
  rm -rf $O; O=$KEEP/p$p
  echo "grid $p wall $(( $(date +%s) - s )) s lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $O/fills.tsv)"
  a=$(awk -F'\t' 'NR==1||$1==1504' $O/fills.tsv | md5sum | cut -c1-32); b=$(md5sum < $T/run-db/p$p/fills.tsv | cut -c1-32)
  echo "grid $p gate1504 $([ $a = $b ] && echo equal || echo DIFFER)"
  a=$(awk -F'\t' '$1==3300' $O/fills.tsv | md5sum | cut -c1-32); b=$(awk -F'\t' '$1==3300' $OLD/p$p/fills.tsv | md5sum | cut -c1-32)
  echo "grid $p gate3300 $([ $a = $b ] && echo equal || echo DIFFER) rows $(awk -F'\t' '$1==3300' $O/fills.tsv | wc -l) of $(awk -F'\t' '$1==3300' $OLD/p$p/fills.tsv | wc -l)"
done
p42_lock_release
rm -rf $S
echo DONE
