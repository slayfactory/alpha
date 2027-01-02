#!/bin/bash
# Glue (TK-1129), on srv: one line a doctored day of the verifier's set (`mut.py`), before and after: unexplained beside the
# replay, orders / equal of «beside the backtest», and the words the case adds to the undoctored day. usage: attack-table.sh <dir>
cd "$1" || exit 1
for c in $(ls before | sort); do
  case $c in 00*|01*|03*|04*|05*|06*|08*|09*|10*|11*|12*|13*|14*|18*|22*|23*|24*|25*|26*) ;; *) continue ;; esac
  for side in before after; do
    f=$side/$c/live.txt
    step=$(grep -m1 '^STEP' "$f" | sed -E 's/.*unexplained ([0-9]+) beside the engine, ([0-9]+) beside our replay.*/\1+\2/;s/STEP \(a\) //')
    sum=$(grep -m1 '^orders ' "$f" | sed -E 's/^orders ([0-9]+), equal ([0-9]+).*/\1\/\2/')
    echo "$c $side stop=$step orders/equal=$sum"
  done
  diff <(grep -vE '^wall' after/00-base/live.txt) after/$c/live.txt | grep '^>' | grep -vE '^> (STEP|orders|unexplained|[0-9-]+: |not listened|backtest sends|count from)' | head -6 | cut -c1-200 | sed 's/^/      /'
done
