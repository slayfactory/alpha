#!/bin/bash
# Glue: TK-1129, srv: a month whose splice lacked `macd-shape.tsv`: the merge of that file again, then the post stages.
# usage: queue-exact-redo.sh <range> <month or "">
set -euo pipefail
export LC_ALL=C
W=/root/tk1129-xq2; cd $W; S=$W/$1${2:+-$2}
for p in 0 500 250 750; do
  [ -s $S/coins2.txt ] || break
  awk -F'\t' 'NR==FNR{c[$1]=1; next} FNR==1{at=0; for(i=1;i<=NF;i++) if($i=="coin") at=i; if(!at) exit 1; seen++; if(seen==1) print; next} seen==1{if(!($at in c)) print; next} {print}' $S/coins2.txt $S/pass1/p$p/macd-shape.tsv $S/part2/pass2/p$p/macd-shape.tsv > $S/pass2/p$p/macd-shape.tsv
done
export CELLS="3504 3511 3711 3516 3716 3811 3904 3911" POSTCELLS=${POSTCELLS:-"3504 3511 3711"}
export DUMPS=${DUMPS:-$'4 8504:8704 e4x4\n8 8511:8711 e11x8\n4 8511:8711 e11x4\n8 8504:8704 e4x8'}
M=$2 ENGINE=$W/alpha-wickentry.xf STOPS=${STOPS:-0,4,6,8,100,104,106,108} QSTOPS=${QSTOPS:-4,8} WALK_THREADS=2 THREADS=3 bash queue-exact.sh $1 news walk quotes dump >> $S.log 2>&1
echo "redo $1 $2 $(date -u +%T)"
