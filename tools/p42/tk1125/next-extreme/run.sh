#!/bin/sh
# Glue: TK-1125 PS-1495, the run of key wx: wx 1 / 2 / 12 x source 5 % (401) and 4 % (421), four grids, 538 coins on the short windows; computes nothing.
# systemd-run --unit=tk1125-wx --collect -p MemoryMax=40G flock /data/p42-engine.lock sh /data/tk1125/next-extreme/run.sh
set -eu
P=/data/tk1125/next-extreme; L=/data/tk1125/line-flight; CTX=/data/tk1125/blow-elsewhere/ctx; BIN=$P/alpha-wickentry
cd $P; md5sum $BIN $CTX/*/windows.tsv $CTX/*/ticks.tsv
BLOCKS=2026-10:2026-10-01:2026-10-31,2026-11:2026-11-01:2026-11-30,2026-12:2026-12-01:2026-12-18
for p in 0 500 250 750; do
  free=$(df --output=avail -BG / | tail -1 | tr -dc 0-9); [ "$free" -ge 15 ] || { echo "only $free GB free"; exit 1; }
  O=$P/run/p$p; mkdir -p $O; s=$(date +%s)
  awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print;next} $1==401||$1==421{if (sub(/;topn=25;/,";topn=0;",$3)!=1) exit 3; b=$3; n=$7; c=$1; print; $1=1000+c; $3=b";wx=2"; $7=n"-wx2"; print; $1=2000+c; $3=b";wx=12"; $7=n"-wx12"; print}' $L/cells-p$p.tsv > $O/cells.in
  [ "$(wc -l < $O/cells.in)" -eq 7 ]
  $BIN retune run --stage dump-site --cells $O/cells.in --ctx-root $CTX --blocks $BLOCKS --phases $p --threads 8 --d0 10000 --marks --dump-fills --no-overlays --timeout-s 900 --out $O > $O/stdout.json 2> $O/stderr.log || { tail -5 $O/stderr.log; exit 1; }
  echo "grid $p wall $(( $(date +%s) - s )) s $(du -sh $O | cut -f1)"
  # gate 1 of PS-1495: the first lots of wx=12 are those of wx=1, field by field (the cell column and the running numbers ep / pos / lot aside, rows sorted)
  for c in 401 421; do
    awk -F'\t' -v c=$c '$1==c' $O/fills.tsv | cut -f2,3,5,8- | sort > $O/g1.a
    awk -F'\t' -v c=$((2000+c)) '$1==c && $9!=102' $O/fills.tsv | cut -f2,3,5,8- | sort > $O/g1.b
    echo "grid $p gate1 $c only-wx1 $(comm -23 $O/g1.a $O/g1.b | wc -l) only-wx12 $(comm -13 $O/g1.a $O/g1.b | wc -l) of $(wc -l < $O/g1.a) second $(awk -F'\t' -v c=$((2000+c)) '$1==c && $9==102' $O/fills.tsv | wc -l)"
    rm $O/g1.a $O/g1.b
  done
done
df -h / | tail -1
