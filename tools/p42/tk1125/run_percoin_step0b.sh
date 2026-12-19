#!/bin/bash
# TK-1125 per-coin step 0 / 0b (counts only, no walk, no dd, no money): the manifests of the parts and the two `alpha-wick percoin` runs. Glue only: the counting is Rust (`src/wickwalk/percoin.rs`).
# usage (srv): bash run_percoin_step0b.sh control            -> step 0a over the stored A and B walks (the control: must equal `kb/task/TK-1125/per-coin/step0a.md`)
#              bash run_percoin_step0b.sh blind MONTH ...   -> step 0b over the months (UTC days FIRST_LAST, time order, built by run_percoin_months.sh) + A (14.10 - 13.11) as the last month; the test months are B and A
set -u
R=${R:-/data/tk1125/percoin}; BIN=${BIN:-$R/bin/alpha-wick}; S=stk-rgk0.25-offw
B=2026-09-14_2026-10-13; A=2026-10-14_2026-11-13
TAGS="r3-ph0 r3-ph250 r3-ph500 r3-ph750 r2-ph0 r2-ph250 r2-ph500 r2-ph750"
wall() { echo "WALL $1 rc=$2 $(awk -v a="$3" -v b="$(date +%s.%N)" 'BEGIN{printf "%.3f", b-a}') s" | tee -a "$R/wall.txt"; }
# the stored walks: A = the coin-lever walk (`wickwalk/in` fills, `wickwalk/coin/out/coin-<tag>` rows), B = R7's (`r7-month-b/run/walk/<tag>`)
a_rows() { for t in $TAGS; do printf '%s\t%s\t%s\t/data/tk1125/wickwalk/in/fills-%s.tsv\t/data/tk1125/wickwalk/coin/out/coin-%s\n' "$1" $S $t $t $t; done; }
b_rows() { for t in $TAGS; do printf '%s\t%s\t%s\t%s/fills-%s.tsv\t/data/tk1125/r7-month-b/run/walk/%s\n' "$1" $S $t "$2" $t $t; done; }
case "${1:-}" in
control)
  { a_rows A; b_rows B /data/tk1125/r7-month-b/run/entries; } > $R/parts-control.tsv
  s=$(date +%s.%N); $BIN percoin step0 --parts $R/parts-control.tsv --out $R/step0-control.md; rc=$?; wall percoin-step0-control $rc $s ;;
blind)
  shift
  : > $R/parts-blind.tsv
  for m in "$@"; do
    if [ "$m" = "$B" ]; then
      for t in $TAGS; do printf '%s\t%s\t%s\t%s/%s/entries1/fills-%s.tsv\t/data/tk1125/r7-month-b/run/walk/%s\n' $m $S $t $R $m $t $t >> $R/parts-blind.tsv; done
    else
      for t in $TAGS; do printf '%s\t-\t%s\t%s/%s/entries1/fills-%s.tsv\t-\n' $m $t $R $m $t >> $R/parts-blind.tsv; done
    fi
  done
  a_rows $A >> $R/parts-blind.tsv
  mkdir -p $R/blind
  s=$(date +%s.%N); $BIN percoin blind --parts $R/parts-blind.tsv --test $B,$A --out $R/blind; rc=$?; wall percoin-blind $rc $s ;;
*) echo "usage: $0 control | blind MONTH..."; exit 2 ;;
esac
