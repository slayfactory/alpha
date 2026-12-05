#!/bin/bash
set -uo pipefail
R=/data/tk897; T=/data/p42-tk621
BIN=/data/tk886/bin/alpha-tk886; GRAPH=/data/p42-review/fx300rk-jw33-0221/graph.json; G=/data/tk886/gate/hist
mkdir -p $R/var; head -1 /data/tk893/code/cells-batch2.txt > $R/var/n0.txt
declare -A T0=([m06]=2026-05-12 [wa]=2026-06-17 [wb]=2026-07-25 [wc]=2026-09-01 [n1]=2026-10-25)
declare -A TR=([m06]=/data/p42-tk686/wj/aggtrades [wa]=$T/wa/aggtrades [wb]=$T/wb/aggtrades [wc]=$T/wc/aggtrades [n1]=$T/n1/aggtrades)
declare -A CA=([m06]=/data/p42-tk686/wj/cache [wa]=$T/wa/cache [wb]=$T/wb/cache [wc]=$T/wc/cache [n1]=$T/n1/cache)
declare -A SY=([m06]=/data/p42-tk700/universe/m06.txt [wa]=$T/wa/symbols-crypto.txt [wb]=$T/wb/symbols-crypto.txt [wc]=/data/p42-tk790/syms-wc.txt [n1]=/data/p42-tk790/syms-n1.txt)
for w in ${WINS:-m06 wa wb wc n1}; do
  python3 $R/fix_tree.py $w ${TR[$w]} $R/fix-$w/aggtrades || { echo "stub fail $w"; continue; }
  exec 9>>/data/p42-engine.lock; flock -w 3600 9
  while pgrep -af "breakout tick" | grep -v -e pgrep -e "/data/tk855/bot/" -e flock > /dev/null; do sleep 5; done
  rm -rf $R/out-fix-$w; s=$(date +%s)
  P42_T0=${T0[$w]} P42_SIDES=short $BIN breakout tick --cache ${CA[$w]} --trades $R/fix-$w/aggtrades --variants $R/var/n0.txt --out $R/out-fix-$w --symbols "$(cat ${SY[$w]})" \
    --threads 4 --cap-gb 20 --tick-store /data/p42-tk599/tick-store --tick-store-cap-gb 3 --tick-store-min-free-gb 5 --graph $GRAPH --keep-orders --ftab @hot > $R/fix-$w.log 2>&1
  echo "$w rc=$? $(( $(date +%s)-s )) s trades stub $(( $(wc -l < $R/out-fix-$w/n0/short-trades.csv)-1 )) gate $(( $(wc -l < $G/$w/c5n/short-trades.csv)-1 ))"
  cmp -s $R/out-fix-$w/n0/short-trades.csv $G/$w/c5n/short-trades.csv && echo "$w BYTE-EQUAL gate" || echo "$w DIFF gate"
  grep -E "файлов|tick-store" $R/fix-$w.log | head -2 | cut -c1-200
  exec 9>&-
done
