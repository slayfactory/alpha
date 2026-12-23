#!/bin/sh
# Glue: TK-1125 PS-1495, the byte gate of key wx: cells 401 / 421 of line-flight with wx=1 on the engine's coin list; computes nothing.
# systemd-run --unit=tk1125-wx-gate --collect -p MemoryMax=40G flock /data/p42-engine.lock sh /data/tk1125/next-extreme/gate.sh
set -eu
P=/data/tk1125/next-extreme; L=/data/tk1125/line-flight; CTX=/data/tk1125/retune-v3/ctx/one; BIN=$P/alpha-wickentry
cd $P; md5sum $BIN
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
ONLY=$(for b in 2026-10 2026-11 2026-12; do tail -n +2 $CTX/$b/windows.tsv | cut -f2; done | sort -u | grep -vx LYNUSDT | paste -sd,)
for p in 0 500 250 750; do
  O=$P/gate/p$p; mkdir -p $O; s=$(date +%s)
  awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print;next} $1==401||$1==421{$3=$3";wx=1"; print}' $L/cells-p$p.tsv > $O/cells.in
  [ "$(wc -l < $O/cells.in)" -eq 3 ]
  $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $CTX --blocks $BLOCKS --only $ONLY --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 600 --out $O > $O/stdout.json 2> $O/stderr.log || { tail -5 $O/stderr.log; exit 1; }
  for f in fills blow-orders; do
    awk -F'\t' 'NR==1||$1==401||$1==421' $L/run/p$p/$f.tsv > $O/$f.ref
    if cmp -s $O/$f.ref $O/$f.tsv; then v=equal; else v=DIFFER; fi
    echo "grid $p $f $v rows $(wc -l < $O/$f.tsv) ref $(wc -l < $O/$f.ref) md5 $(md5sum < $O/$f.tsv | cut -c1-32)"
  done
  echo "grid $p wall $(( $(date +%s) - s )) s"
  find $O -type f ! -name fills.tsv ! -name blow-orders.tsv ! -name stderr.log -delete
done
