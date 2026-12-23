#!/bin/sh
# Glue: TK-1125, the key wx after the merge of master 1cf78b57c: the byte gate (cells 401 / 421 with wx=1 against line-flight) and the run of
# wx 1 / 2 / 12 again against run/; computes nothing. The merged robot adds the column `dropped` to blow-orders.tsv: it is cut before cmp.
# systemd-run --unit=tk1125-wx-merged --collect -p MemoryMax=40G flock /data/p42-engine.lock sh /data/tk1125/next-extreme/merged.sh
set -eu
P=/data/tk1125/next-extreme; L=/data/tk1125/line-flight; BIN=$P/alpha-wickentry
cd $P; md5sum $BIN
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
nodrop() { awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) if($i=="dropped") d=i} {s=""; o=""; for(i=1;i<=NF;i++) if(i!=d){o=o s $i; s="\t"} print o}' "$1"; }
same() { if cmp -s "$1" "$2"; then echo equal; else echo DIFFER; fi; }
CTX=/data/tk1125/retune-v3/ctx/one
ONLY=$(for b in 2026-10 2026-11 2026-12; do tail -n +2 $CTX/$b/windows.tsv | cut -f2; done | sort -u | grep -vx LYNUSDT | paste -sd,)
for p in 0 500 250 750; do
  O=$P/merged/gate/p$p; mkdir -p $O; s=$(date +%s)
  awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print;next} $1==401||$1==421{$3=$3";wx=1"; print}' $L/cells-p$p.tsv > $O/cells.in
  [ "$(wc -l < $O/cells.in)" -eq 3 ]
  $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $CTX --blocks $BLOCKS --only $ONLY --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 600 --out $O > $O/stdout.json 2> $O/stderr.log || { tail -5 $O/stderr.log; exit 1; }
  for f in fills blow-orders; do
    awk -F'\t' 'NR==1||$1==401||$1==421' $L/run/p$p/$f.tsv > $O/$f.ref
    nodrop $O/$f.tsv > $O/$f.cut
    echo "gate grid $p $f $(same $O/$f.ref $O/$f.cut) rows $(wc -l < $O/$f.cut) ref $(wc -l < $O/$f.ref)"
  done
  echo "gate grid $p wall $(( $(date +%s) - s )) s"
  rm -rf $O
done
CTX=/data/tk1125/blow-elsewhere/ctx
for p in 0 500 250 750; do
  free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -ge 15 ] || { echo "only $free GB free"; exit 1; }
  O=$P/merged/run/p$p; mkdir -p $O; s=$(date +%s)
  cp $P/run/p$p/cells.in $O/cells.in
  $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $CTX --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 900 --out $O > $O/stdout.json 2> $O/stderr.log || { tail -5 $O/stderr.log; exit 1; }
  nodrop $O/blow-orders.tsv > $O/blow-orders.cut
  echo "run grid $p fills $(same $P/run/p$p/fills.tsv $O/fills.tsv) rows $(wc -l < $O/fills.tsv) blow-orders $(same $P/run/p$p/blow-orders.tsv $O/blow-orders.cut) rr-lots $(same $P/run/p$p/rr-lots.tsv $O/rr-lots.tsv)"
  for c in 401 1401 2401 421 1421 2421; do
    a=$(awk -F'\t' -v c=$c '$1==c' $P/run/p$p/fills.tsv | md5sum | cut -c1-32); b=$(awk -F'\t' -v c=$c '$1==c' $O/fills.tsv | md5sum | cut -c1-32)
    echo "run grid $p cell $c fills $([ $a = $b ] && echo equal || echo DIFFER)"
  done
  echo "run grid $p wall $(( $(date +%s) - s )) s"
  rm -rf $O
done
df -h / | tail -1
