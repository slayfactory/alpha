#!/bin/bash
# Glue: TK-1125 H-536 (reject-news-draft.md), the engine turn: cell 1504 (gate), copies with the news of a refusal `nr` ms after the arrival
# (0, 1, 2), the network at 8 ms (`bf` = `ml` = 8) with the news at 0, and the stored 8 ms cell 1808 (the news at 8), four grids, context
# thin-window/ctx-db, as hold/run.sh. Gates: 1504 = thin-window/run-db and 1808 = delay/run byte for byte. The pass writes into /dev/shm;
# fills, lots and tables stay in KEEP. Computes nothing.
# systemd-run --unit=tk1125-reject --collect -p MemoryMax=40G -p CPUWeight=1000 bash /data/tk1125/reject/run.sh
set -eu
P=/data/tk1125/reject; T=/data/tk1125/thin-window; A=/data/tk1125/all-coins; CTX=$T/ctx-db; BIN=$P/alpha-wickentry-nr; S=/dev/shm/tk1125-reject
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
# cell:d:news
SPEC="3400:4:0 3401:4:1 3402:4:2 9800:8:0 1808:8:8"
KEEP=${KEEP:-/dev/shm/tk1125-reject-run}
mkdir -p $P; cd $P
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
echo "lock taken $(date -u +%T)"; md5sum $BIN
rm -rf $S
for p in 0 500 250 750; do
  O=$S/p$p; mkdir -p $O $KEEP/p$p; s=$(date +%s)
  awk -F'\t' -v spec="$SPEC" 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; row=$0; n=split(spec, c, " ");
    for(i=1;i<=n;i++){split(c[i],x,":"); $0=row; k=$3; q=$4;
      if(x[2]!=4){a=sub(/;bf=4;/, ";bf=" x[2] ";", k)+sub(/;ml=4;/, ";ml=" x[2] ";", k)+sub(/;bf=4;/, ";bf=" x[2] ";", q)+sub(/;ml=4;/, ";ml=" x[2] ";", q); if(a!=4) exit 1}
      if(x[3]!=x[2]){k=k ";nr=" x[3]; q=q ";nr=" x[3]}
      $1=x[1]; $3=k; $4=q; $7="news-" x[2] "-" x[3]; print}}' $A/run/p$p/cells.in > $O/cells.in
  [ "$(wc -l < $O/cells.in)" -eq 7 ]
  $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $CTX --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log || { tail -5 $O/stderr.log; exit 1; }
  for f in fills.tsv fills-parts.tsv fills-cap.tsv macd-shape.tsv blow-orders.tsv rr-lots.tsv run.json cells.tsv cells.in stderr.log; do
    [ ! -e $O/$f ] || cp $O/$f $KEEP/p$p/
  done
  rm -rf $O; O=$KEEP/p$p
  echo "grid $p wall $(( $(date +%s) - s )) s lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $O/fills.tsv)"
  a=$(awk -F'\t' 'NR==1||$1==1504' $O/fills.tsv | md5sum | cut -c1-32); b=$(md5sum < $T/run-db/p$p/fills.tsv | cut -c1-32)
  echo "grid $p gate1504 $([ $a = $b ] && echo equal || echo DIFFER)"
  a=$(awk -F'\t' '$1==1808' $O/fills.tsv | cut -f2- | md5sum | cut -c1-32)
  b=$(awk -F'\t' '$1==1808' /data/tk1125/delay/run/p$p/fills.tsv | cut -f2- | md5sum | cut -c1-32)
  echo "grid $p gate1808 $([ $a = $b ] && echo equal || echo DIFFER)"
done
p42_lock_release
rm -rf $S
echo DONE
