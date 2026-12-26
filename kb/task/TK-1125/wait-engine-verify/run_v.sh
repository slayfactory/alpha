#!/bin/bash
# The verifier's repeat of H-590's engine pass for three cells (1504 live, 6001 bm=0.244, 6007 hd=4), stored binary, 4 threads.
set -eu
P=/data/tk1125/wait-engine; T=/data/tk1125/thin-window; A=/data/tk1125/all-coins; CTX=$T/ctx-db; BIN=$P/alpha-wickentry; S=/dev/shm/tk1125-ev17/run
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
. $A/engine-lock.sh
PRIORITY=research P42_LOCKPY=$A/engine_lock.py p42_lock_acquire || exit 1
md5sum $BIN
for p in 250 500 750 0; do
  O=$S/p$p; mkdir -p $O; s=$(date +%s)
  awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print} $1==1504{print; k=$3; q=$4; $1=6001; $3=k ";bm=0.244"; $4=q ";bm=0.244"; $7="wait-6001"; print; $1=6007; $3=k ";hd=4"; $4=q ";hd=4"; $7="wait-6007"; print}' $A/run/p$p/cells.in > $O/cells.in
  [ "$(wc -l < $O/cells.in)" -eq 4 ]
  $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $CTX --blocks $BLOCKS --phases $p --threads 4 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 1800 --out $O > $O/stdout.json 2> $O/stderr.log || { tail -5 $O/stderr.log; exit 1; }
  for f in $O/*; do case $(basename $f) in fills.tsv|blow-orders.tsv|rr-lots.tsv|cells.tsv|fills-parts.tsv|macd-shape.tsv|cells.in|stderr.log) ;; *) [ -f $f ] && rm -f $f ;; esac; done
  echo "grid $p wall $(( $(date +%s) - s )) s lots $(awk -F'\t' 'NR>1{c[$1]++} END{for(k in c)printf "%s:%d ", k, c[k]}' $O/fills.tsv)"
  for f in fills blow-orders; do a=$(awk -F'\t' 'NR==1||$1==1504' $O/$f.tsv | md5sum | cut -c1-32); b=$(awk -F'\t' 'NR==1||$1==1504' $T/run-db/p$p/$f.tsv | md5sum | cut -c1-32); echo "grid $p gate1504 $f $([ $a = $b ] && echo equal || echo DIFFER)"; done
done
p42_lock_release
echo DONE
