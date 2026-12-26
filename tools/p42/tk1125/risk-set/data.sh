#!/bin/bash
# Glue: TK-1125 H-601 (`kb/task/TK-1125/risk-set.md`), the lots of the two books before any lever on size or after the fill: the base
# (cell 3404, `exit-ahead/in/x1` = the stored one-clock runs) and the 1 s life on the same clock (cell 3405 = `book stop-news` 4 / 4
# over cell 9430 of the stored new-days engine run). Both are walked (`--beyond-after`, our own side's price) and dumped by `book flight
# --lots` with buying power no deposit reaches, every contract: the 500 $ rule is applied by `alpha-look risk-set`. No engine turn.
# systemd-run --unit=tk1125-risk-set-data --collect -p MemoryMax=24G -p CPUQuota=600% -p EnvironmentFile=/root/.chft.env \
#   bash /data/tk1125/risk-set/data.sh
set -eu
W=/data/tk1125/risk-set; S=/dev/shm/tk1125-risk-set
N=/data/tk1125/newdays; NEW=$N/alpha-wickentry; R=$N/2026-10-01_2026-12-18-warm
SITE=/data/tk1125/lev2/bin/alpha-wickentry-site; T=/data/tk1125/thin-window; L=/data/tk1125/line-wait; X=/data/tk1125/exit-ahead/in/x1
GRIDS="0 500 250 750"
C=/data/tk1125/blow-elsewhere/ctx
ticks="$C/2026-10/ticks.tsv $C/2026-11/ticks.tsv $C/2026-12/ticks.tsv"
mkdir -p $W $S; cd $W
s=$(date +%s)
wall() { echo "wall $1 $(( $(date +%s) - s )) s"; s=$(date +%s); }
# the life cell alone out of the four-cell run, then the one-clock copy
for p in $GRIDS; do
  mkdir -p $S/in/p$p
  for f in fills.tsv blow-orders.tsv rr-lots.tsv cells.tsv fills-parts.tsv macd-shape.tsv; do
    awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) if($i=="cell") c=i; if(!c) c=1; print; next} $c==9430' $R/run/p$p/$f > $S/in/p$p/$f
  done
done
runs() { for p in $GRIDS; do printf '%s ' "$1/p$p"; done; }
rm -rf $S/sn
$NEW book stop-news --run $(runs $S/in) --cell 3405:9430:4:4 --ticks /data/p42-tk599/tick-store --out $S/sn --threads 6 > stop-news.tsv
cat stop-news.tsv
for p in $GRIDS; do
  mkdir -p $S/x3405/p$p
  for f in fills.tsv blow-orders.tsv rr-lots.tsv cells.tsv; do
    awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) if($i=="cell") c=i; if(!c) c=1; print; next} $c==3405' $S/sn/p$p/$f > $S/x3405/p$p/$f
  done
  cp $S/sn/p$p/fills-parts.tsv $S/x3405/p$p/
  awk -F'\t' 'BEGIN{OFS="\t"} NR==1{print; next} $1==9430{$1=3405; print}' $S/in/p$p/macd-shape.tsv > $S/x3405/p$p/macd-shape.tsv
  # the one-clock copy of the base must be what the stored runs hold: cell 3404 of the new-days chain against them
  a=$(md5sum < $R/sn/p$p/fills.tsv | cut -c1-32); b=$(awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) if($i=="cell") c=i; print; next} $c==3404' $X/p$p/fills.tsv | md5sum | cut -c1-32)
  c=$(awk -F'\t' 'NR==1{for(i=1;i<=NF;i++) if($i=="cell") c=i; print; next} $c==3404' $R/sn/p$p/fills.tsv | md5sum | cut -c1-32)
  echo "grid $p cell 3404 new-days chain vs stored: $([ $b = $c ] && echo equal || echo DIFFER) (life lots $(( $(wc -l < $S/x3405/p$p/fills.tsv) - 1 )))"
done
wall stop-news
awk -F'\t' 'BEGIN{OFS="\t"} {print} $1==1504{$1=3404; print; $1=3405; print}' $T/names.tsv > names.tsv
[ -d $S/store ] || cp -as /data/tk1125/book-store $S/store
printf 'AKEUSDT\t1793897997398\n' > $S/arrival.tsv
$SITE book store --list $S/arrival.tsv --store $S/store --threads 2 --streams 1
base=""; for p in $GRIDS; do base="$base $L/run/p$p"; done
for cell in 3404 3405; do
  if [ $cell = 3404 ]; then dirs=$(runs $X); else dirs=$(runs $S/x3405); fi
  D=$W/c$cell; mkdir -p $D
  fills=""; for r in $dirs; do fills="$fills $r/fills.tsv"; done
  if [ ! -s $D/walk.done ]; then
    $SITE book walk --beyond-after --fills $fills --store $S/store --threads 6 --out $S/walk-$cell.tsv > $D/walk.summary 2> $D/walk.err || { tail -20 $D/walk.err; exit 1; }
    echo 1 > $D/walk.done
  fi
  wall walk-$cell
  $SITE book flight --run $dirs --walk $S/walk-$cell.tsv --base-run $base --base-walk $L/walk.tsv --names $W/names.tsv --store $S/store --threads 3 --out $D/flight \
    --lots-cell $cell --lots $D --beyond-after --lots-own --lots-ticks $ticks --lots-step-under 1 --buying-power 1000000000 > $D/flight.log 2> $D/flight.err || { tail -5 $D/flight.err; exit 1; }
  echo "c$cell lots $(( $(wc -l < $D/lots.tsv) - 1 ))"
  wall flight-$cell
  mkdir -p $D/runs
  i=0; for r in $dirs; do mkdir -p $D/runs/p$i; cp $r/blow-orders.tsv $r/rr-lots.tsv $D/runs/p$i/; i=$((i + 1)); done
done
rm -rf $S/store $S/in $S/sn
du -sh $W $S; df -h / /dev/shm | tail -2
echo DONE
