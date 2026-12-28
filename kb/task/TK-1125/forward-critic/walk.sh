#!/bin/bash
# TK-1125 critic H-619: later sales of the stopped lots of cells 3404 / 7101 (times the pass's own walk lacks), into /tmp only; no engine run
set -euo pipefail
R=$1; S=/tmp/tk1125-po/$R/new4; W=/tmp/tk1125-fwdcrit/w-$R; mkdir -p $W/in
for p in 0 500 250 750; do mkdir -p $W/in/p$p; awk -F'\t' 'NR==1{for(i=1;i<=NF;i++)h[$i]=i;print;next} ($h["cell"]==3404||$h["cell"]==7101)&&$h["how"]==4' $S/in/p$p/fills.tsv > $W/in/p$p/fills.tsv; ln -sfn $S/in/p$p/macd-shape.tsv $W/in/p$p/macd-shape.tsv; done
cd $W; s=$(date +%s)
/data/tk1125/newdays/alpha-wickentry.b48be59a book walk --beyond-after --fills in/p0/fills.tsv in/p500/fills.tsv in/p250/fills.tsv in/p750/fills.tsv --store $S/store --stored-only --stop-at 0,1,4,28,108,508 --ticks /data/p42-tk599/tick-store --signal "mx=1;mr=P;mi=0;mo=0;mw=250;ml=4;mt=2;mf=12;ms=104;mg=42" --grid-mo 0:125,250:187,500:0,750:62 --threads 2 --out $W/walk.tsv > $W/walk.summary 2> $W/walk.err
echo "ok $(( $(date +%s) - s )) s" > $W/rc
